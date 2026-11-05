import assert from 'node:assert/strict';
import test from 'node:test';
import { frameBounds, meshBuffers, surfaceParams, viewKey } from '../src/viewer-model.ts';
import type { Mesh } from '../src/types.ts';

const THREE_DEG = Math.PI / 180;

const triangle: Mesh = {
  positions: [[0, 0, 0], [1, 0, 0], [0, 2, 0.5]],
  triangles: [[0, 1, 2]],
  normals: [],
  uvs: [],
};

test('mesh buffers flatten positions and indices and keep only complete optional attributes', () => {
  const plain = meshBuffers(triangle);
  assert.ok(plain);
  assert.deepEqual([...plain.positions], [0, 0, 0, 1, 0, 0, 0, 2, 0.5]);
  assert.ok(plain.indices instanceof Uint32Array);
  assert.deepEqual([...plain.indices], [0, 1, 2]);
  assert.equal(plain.normals, null, 'missing normals are computed by the renderer');
  assert.equal(plain.uvs, null);

  const full = meshBuffers({ ...triangle, normals: [[0, 0, 1], [0, 0, 1], [0, 1, 0]], uvs: [[0, 0], [1, 0], [0.5, 1]] });
  assert.ok(full);
  assert.deepEqual([...full.normals!], [0, 0, 1, 0, 0, 1, 0, 1, 0]);
  assert.deepEqual([...full.uvs!], [0, 0, 1, 0, 0.5, 1]);

  const partial = meshBuffers({ ...triangle, normals: [[0, 0, 1]], uvs: [[0, 0]] });
  assert.ok(partial);
  assert.equal(partial.normals, null, 'normals must cover every position');
  assert.equal(partial.uvs, null, 'UVs must cover every position');
});

test('every triangle lands at its own offset in the index buffer', () => {
  const quad = meshBuffers({ ...triangle, triangles: [[0, 1, 2], [2, 1, 0]] });
  assert.deepEqual([...quad!.indices], [0, 1, 2, 2, 1, 0]);
});

test('empty meshes produce no buffers', () => {
  assert.equal(meshBuffers({ ...triangle, positions: [] }), null);
  assert.equal(meshBuffers({ ...triangle, triangles: [] }), null);
});

test('surface parameters follow the material and fall back to a neutral surface', () => {
  assert.deepEqual(surfaceParams({ base_color: [0.1, 0.2, 0.3, 0.5], metallic: 0.9, roughness: 0.25 }), {
    rgb: [0.1, 0.2, 0.3], opacity: 0.5, transparent: true, roughness: 0.25, metalness: 0.9,
  });
  assert.deepEqual(surfaceParams(null), { rgb: [0.68, 0.73, 0.82], opacity: 1, transparent: false, roughness: 0.72, metalness: 0.05 });
  assert.equal(surfaceParams({ base_color: [1, 1, 1, 0.999], metallic: 0, roughness: 1 }).transparent, false, 'near-opaque stays opaque');
  assert.equal(surfaceParams({ base_color: [1, 1, 1, 0.998], metallic: 0, roughness: 1 }).transparent, true);
});

test('framing keeps the bounding sphere inside the narrower field of view', () => {
  const square = frameBounds([-1, -1, -1], [1, 1, 1], 90, 1);
  assert.ok(square);
  const radius = Math.sqrt(3);
  const distance = radius / Math.sin(Math.PI / 4);
  assert.deepEqual(square.target, [0, 0, 0]);
  assert.ok(Math.abs(Math.hypot(...square.position) - distance) < 1e-9, 'camera sits at the fitting distance');
  const direction = square.position.map((value) => value / distance);
  const expected = [1, -1.15, 0.92].map((value, _, all) => value / Math.hypot(...all));
  direction.forEach((value, index) => assert.ok(Math.abs(value - expected[index]) < 1e-9, 'camera looks from the front-right, above'));
  assert.ok(Math.abs(square.near - radius / 5000) < 1e-12);
  assert.ok(Math.abs(square.far - (distance + radius * 8)) < 1e-9);

  const portrait = frameBounds([-1, -1, -1], [1, 1, 1], 90, 0.5);
  assert.ok(portrait);
  const halfHorizontal = Math.atan(Math.tan(Math.PI / 4) * 0.5);
  assert.ok(Math.abs(Math.hypot(...portrait.position) - radius / Math.sin(halfHorizontal)) < 1e-9, 'a narrow view backs the camera off');

  const offset = frameBounds([10, 20, 30], [12, 22, 32], 90, 1);
  assert.deepEqual(offset?.target, [11, 21, 31]);

  const tiny = frameBounds([0, 0, 0], [0, 0, 0], 38, 1);
  assert.ok(tiny);
  assert.equal(tiny.near, 0.0001, 'the near plane never comes closer than 0.1 mm');
  assert.ok(Math.abs(Math.hypot(...tiny.position) - 0.01 / Math.sin(THREE_DEG * 19)) < 1e-12, 'degenerate bounds use a 1 cm radius');
  const deep = frameBounds([0, 0, 0], [0, 0, 0], 179, 1);
  assert.ok(deep);
  assert.ok(Math.abs(deep.far - deep.near * 1000) < 1e-12, 'the far plane keeps at least three decades of depth');
  assert.equal(frameBounds([1, 0, 0], [0, 0, 0], 38, 1), null, 'empty bounds frame nothing');
});

test('keyboard keys orbit, dolly and fit; modified or unknown keys do nothing', () => {
  const press = (key: string, extra: Partial<Record<'shiftKey' | 'altKey' | 'ctrlKey' | 'metaKey', boolean>> = {}) =>
    viewKey({ key, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false, ...extra });
  const step = Math.PI / 36;
  assert.deepEqual(press('ArrowLeft'), { kind: 'orbit', left: step, up: 0 });
  assert.deepEqual(press('ArrowRight'), { kind: 'orbit', left: -step, up: 0 });
  assert.deepEqual(press('ArrowUp'), { kind: 'orbit', left: 0, up: step });
  assert.deepEqual(press('ArrowDown'), { kind: 'orbit', left: 0, up: -step });
  assert.deepEqual(press('ArrowLeft', { shiftKey: true }), { kind: 'orbit', left: Math.PI / 18, up: 0 }, 'Shift takes larger steps');
  for (const key of ['+', '=']) assert.deepEqual(press(key), { kind: 'dolly', direction: 'in', factor: 0.82 });
  for (const key of ['-', '_']) assert.deepEqual(press(key), { kind: 'dolly', direction: 'out', factor: 0.82 });
  assert.deepEqual(press('Home'), { kind: 'fit' });
  assert.equal(press('a'), null);
  for (const modifier of ['altKey', 'ctrlKey', 'metaKey'] as const) assert.equal(press('ArrowLeft', { [modifier]: true }), null, modifier);
});
