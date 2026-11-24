import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import test from 'node:test';
import { Generator } from '../src/generator.ts';
import { buildRecipe, graphEdgeCount, PRESETS, selectPreset } from '../src/presets.ts';
import { DEFAULT_SETTINGS, parseSettings, settingsQuery, validateSettings } from '../src/state.ts';
import { CONTROL_LIMITS, MAX_GRAPH_EDGES, MAX_GRAPH_NODES, type AssetReport, type Settings } from '../src/types.ts';

class FakeWorker {
  onmessage: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  onmessageerror: (() => void) | null = null;
  terminated = false;
  readonly messages: unknown[] = [];
  options: WorkerOptions | undefined;

  postMessage(message: unknown): void {
    this.messages.push(message);
  }

  terminate(): void {
    this.terminated = true;
  }
}

function installBrowserMocks(): { workers: FakeWorker[]; restore: () => void } {
  const workerDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'Worker');
  const documentDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'document');
  const workers: FakeWorker[] = [];
  class TrackedWorker extends FakeWorker {
    constructor(_url: URL, options?: WorkerOptions) {
      super();
      this.options = options;
      workers.push(this);
    }
  }
  Object.defineProperty(globalThis, 'Worker', { configurable: true, value: TrackedWorker });
  Object.defineProperty(globalThis, 'document', { configurable: true, value: { baseURI: 'https://example.test/demo/' } });
  return {
    workers,
    restore(): void {
      if (workerDescriptor) Object.defineProperty(globalThis, 'Worker', workerDescriptor);
      else Reflect.deleteProperty(globalThis, 'Worker');
      if (documentDescriptor) Object.defineProperty(globalThis, 'document', documentDescriptor);
      else Reflect.deleteProperty(globalThis, 'document');
    },
  };
}

function completeWorker(worker: FakeWorker): void {
  const message = worker.messages[0] as { id: number };
  const report = { schema_version: 1 } as AssetReport;
  const glb = Uint8Array.of(0x67, 0x6c, 0x54, 0x46).buffer;
  worker.onmessage?.({ data: { type: 'result', id: message.id, report, glb } } as MessageEvent);
}

test('seven deterministic presets cover the native graph v1 operation set', () => {
  assert.deepEqual(PRESETS.map(({ id }) => id), ['rock', 'asteroid', 'boulders', 'rover', 'terrain', 'assembly', 'primitives']);
  const operations = new Set<string>();
  for (const preset of PRESETS) {
    const recipe = JSON.parse(buildRecipe({ ...DEFAULT_SETTINGS, preset: preset.id })) as {
      schema_version: number;
      generator: string;
      objects: { geometry: { graph: { nodes: Record<string, { op: string }> } } }[];
    };
    assert.equal(recipe.schema_version, 1);
    assert.equal(recipe.generator, 'native');
    for (const object of recipe.objects) {
      for (const node of Object.values(object.geometry.graph.nodes)) operations.add(node.op);
    }
  }
  assert.deepEqual([...operations].sort(), [
    'Cone', 'Cube', 'Cylinder', 'Grid', 'Join', 'NoiseDisplace', 'Transform', 'UvSphere',
  ]);
});

test('every object references a declared material and every declared material is used', () => {
  for (const preset of PRESETS) {
    const recipe = JSON.parse(buildRecipe({ ...DEFAULT_SETTINGS, preset: preset.id })) as {
      objects: { name: string; material: string }[];
      materials: Record<string, { base_color: number[]; metallic: number; roughness: number }>;
    };
    const used = new Set(recipe.objects.map(({ material }) => material));
    assert.deepEqual([...used].sort(), Object.keys(recipe.materials).sort(), `${preset.id} materials`);
    assert.equal(new Set(recipe.objects.map(({ name }) => name)).size, recipe.objects.length, `${preset.id} object names are unique`);
    for (const material of Object.values(recipe.materials)) {
      assert.ok([...material.base_color, material.metallic, material.roughness].every((value) => value >= 0 && value <= 1), `${preset.id} material values`);
    }
  }
  const rover = JSON.parse(buildRecipe({ ...DEFAULT_SETTINGS, preset: 'rover' })) as { objects: { name: string; material: string }[] };
  assert.ok(new Set(rover.objects.map(({ material }) => material)).size >= 4, 'the rover combines several materials');
});

test('selecting a preset applies its look and keeps seed, detail and scale', () => {
  const current: Settings = { ...DEFAULT_SETTINGS, seed: '42', detail: 5, scale: 2, color: '#123456', roughness: 0.1, amplitude: 0.01, frequency: 7 };
  for (const preset of PRESETS) {
    const next = selectPreset(current, preset.id);
    assert.deepEqual(validateSettings(next), next, `${preset.id} look is within the control limits`);
    assert.equal(next.preset, preset.id);
    assert.deepEqual([next.seed, next.detail, next.scale], ['42', 5, 2]);
    assert.deepEqual(next, { ...current, ...preset.look, preset: preset.id });
    assert.ok(preset.look.color && preset.look.roughness !== undefined, `${preset.id} sets a surface`);
  }
  assert.deepEqual(selectPreset(DEFAULT_SETTINGS, 'rock'), DEFAULT_SETTINGS, 'the default settings are the rock look');
  assert.notEqual(selectPreset(current, 'rover').color, selectPreset(current, 'asteroid').color);
});

// Node versions can differ in the last bit of an sRGB conversion. Keep every other value exact.
function presetSnapshot(input: string): string {
  const recipe = JSON.parse(input) as { materials: Record<string, { base_color: number[] }> };
  for (const material of Object.values(recipe.materials)) {
    material.base_color = material.base_color.map((channel, index) =>
      index < 3 ? Number(channel.toPrecision(15)) : channel);
  }
  return JSON.stringify(recipe);
}

const PINNED_PRESET_DIGESTS: Record<string, string> = {
  rock: '0f782dc37c610c0e1440f8fd32797d063ef942b74a2f75e20e4351040b54bde7',
  asteroid: '9469fa2352a33c8d3595aee322c65429f7469632279a4dad23dbbe08274090bb',
  boulders: '5cea6440ede766db21f366ef65ece1472f3f3bde5122b6d4daa5845d491b126e',
  rover: 'e31791162ffe876abe8daee2ef9913199d3c7d514f8cf323a8aa8f56dca2f34e',
  terrain: 'f4696d43daa86fc2e3ad5611b8b897abd5ca3178207773daace9d5ff2b828e9b',
  assembly: 'ff5a37b887ccf26457811e3e203e0d4cca588ac3f0c2c9fd4f070804a0bcd154',
  primitives: '6c15a681528b216603695a9b2002fdbef8b25bead2e31059ac801a5865bcdbb8',
};

test('preset recipes are pinned so existing share links keep reproducing the same asset', () => {
  const variants: Partial<Settings>[] = [
    {},
    { detail: 1, amplitude: 0, frequency: 0.1, scale: 0.25, color: '#000000', roughness: 0 },
    { detail: 5, amplitude: 0.45, frequency: 8, scale: 3, color: '#ffffff', roughness: 1 },
    { detail: 2, amplitude: 0.07, frequency: 3.3, scale: 1.35, color: '#0a3d73', roughness: 0.3 },
  ];
  const digests = Object.fromEntries(PRESETS.map((preset) => {
    const recipes = variants.map((variant) => buildRecipe({ ...DEFAULT_SETTINGS, ...preset.look, ...variant, preset: preset.id }));
    return [preset.id, createHash('sha256').update(recipes.map(presetSnapshot).join('\n')).digest('hex')];
  }));
  assert.deepEqual(digests, PINNED_PRESET_DIGESTS);
});

test('selecting an unknown preset is rejected', () => {
  assert.throws(() => selectPreset(DEFAULT_SETTINGS, 'moon' as Settings['preset']), /unknown preset moon/);
});

test('graph edges count every input reference and presets stay within the demo graph limits', () => {
  assert.equal(graphEdgeCount({
    a: { op: 'Cube' },
    joined: { op: 'Join', inputs: ['a', 'a'] },
    moved: { op: 'Transform', input: 'joined' },
  }), 3);
  for (const preset of PRESETS) {
    for (const detail of [CONTROL_LIMITS.detail.min, CONTROL_LIMITS.detail.max]) {
      const recipe = JSON.parse(buildRecipe({ ...DEFAULT_SETTINGS, preset: preset.id, detail })) as {
        objects: { geometry: { graph: { nodes: Record<string, Record<string, unknown>> } } }[];
      };
      for (const object of recipe.objects) {
        const { nodes } = object.geometry.graph;
        assert.ok(Object.keys(nodes).length <= MAX_GRAPH_NODES, `${preset.id} node count`);
        assert.ok(graphEdgeCount(nodes) <= MAX_GRAPH_EDGES, `${preset.id} edge count`);
      }
    }
  }
});

test('preset controls alter generated recipe geometry and material values', () => {
  const basic = JSON.parse(buildRecipe(DEFAULT_SETTINGS)) as {
    objects: { geometry: { graph: { nodes: Record<string, Record<string, unknown>> } }; transform: { scale: number[] } }[];
    materials: { surface: { base_color: number[]; roughness: number } };
  };
  const changedSettings: Settings = {
    ...DEFAULT_SETTINGS,
    detail: 5,
    amplitude: 0.32,
    scale: 1.5,
    color: '#ffffff',
    roughness: 0.25,
  };
  const changed = JSON.parse(buildRecipe(changedSettings)) as typeof basic;
  assert.deepEqual(basic.objects[0]?.transform.scale, [1, 1, 1]);
  assert.deepEqual(changed.objects[0]?.transform.scale, [1.5, 1.5, 1.5]);
  assert.equal(changed.objects[0]?.geometry.graph.nodes.sphere?.segments, 48);
  assert.equal(changed.objects[0]?.geometry.graph.nodes.rugged?.amplitude, 0.32);
  assert.deepEqual(changed.materials.surface.base_color, [1, 1, 1, 1]);
  assert.equal(changed.materials.surface.roughness, 0.25);
});

test('share query round-trips settings without converting the seed through a number', () => {
  const settings: Settings = {
    preset: 'assembly',
    seed: '18446744073709551615',
    detail: 4,
    amplitude: 0.27,
    frequency: 3.1,
    scale: 2.25,
    color: '#aabbcc',
    roughness: 0.37,
  };
  assert.deepEqual(parseSettings(settingsQuery(settings)), settings);
  assert.equal(parseSettings(`?seed=${settings.seed}`).seed, settings.seed);
});

test('invalid or out-of-range query values fall back safely to defaults', () => {
  const parsed = parseSettings('?preset=__proto__&seed=18446744073709551616&detail=2.5&amplitude=NaN&frequency=99&scale=0&color=red&roughness=-1');
  assert.deepEqual(parsed, DEFAULT_SETTINGS);
  assert.deepEqual(parseSettings('?seed=0001&preset=unknown'), DEFAULT_SETTINGS);
  assert.equal(Object.prototype.hasOwnProperty.call(Object.prototype, 'polluted'), false);
});

test('settings validation rejects nonfinite, malformed, and out-of-range values', () => {
  assert.throws(() => validateSettings({ ...DEFAULT_SETTINGS, amplitude: Number.NaN }), /amplitude must be finite/);
  assert.throws(() => validateSettings({ ...DEFAULT_SETTINGS, detail: 6 }), /detail must be finite/);
  assert.throws(() => validateSettings({ ...DEFAULT_SETTINGS, seed: '01' }), /leading zeros/);
  assert.throws(() => validateSettings({ ...DEFAULT_SETTINGS, color: '#abc' }), /#RRGGBB/);
});

test('generator supersedes and cancels work by terminating its worker', async () => {
  const browser = installBrowserMocks();
  try {
    const generator = new Generator();
    const superseded = generator.generate('{}', '0');
    const supersededResult = assert.rejects(superseded, { name: 'AbortError' });
    const current = generator.generate('{}', '1');
    const [firstWorker, secondWorker] = browser.workers;
    assert.ok(firstWorker?.terminated);
    assert.ok(secondWorker && secondWorker !== firstWorker);
    await supersededResult;

    completeWorker(secondWorker);
    const result = await current;
    assert.equal(result.report.schema_version, 1);
    assert.deepEqual([...result.glb], [0x67, 0x6c, 0x54, 0x46]);

    const cancelled = generator.generate('{}', '2');
    const cancelledResult = assert.rejects(cancelled, { name: 'AbortError' });
    const activeWorker = browser.workers[1];
    generator.cancel();
    assert.ok(activeWorker?.terminated);
    await cancelledResult;
    generator.dispose();
  } finally {
    browser.restore();
  }
});

test('generator workers carry a name for developer tools, configurable per generator', () => {
  const browser = installBrowserMocks();
  try {
    const main = new Generator();
    const variations = new Generator({ name: 'simforge-variations' });
    void main.generate('{}', '0').catch(() => undefined);
    void variations.generate('{}', '0').catch(() => undefined);
    assert.deepEqual(browser.workers.map((worker) => worker.options), [
      { type: 'module', name: 'simforge-generator' },
      { type: 'module', name: 'simforge-variations' },
    ]);
    main.dispose();
    variations.dispose();
  } finally {
    browser.restore();
  }
});

test('generator timeout terminates the worker and permits recovery', async () => {
  const browser = installBrowserMocks();
  try {
    const generator = new Generator({ timeoutMs: 10 });
    await assert.rejects(generator.generate('{}', '0'), { name: 'TimeoutError' });
    assert.equal(browser.workers[0]?.terminated, true);

    const recovered = generator.generate('{}', '1');
    assert.equal(browser.workers.length, 2);
    assert.notEqual(browser.workers[0], browser.workers[1]);
    completeWorker(browser.workers[1]!);
    await recovered;
    generator.dispose();
  } finally {
    browser.restore();
  }
});

test('share links accept each control limit itself and fall back just outside it', () => {
  for (const key of ['detail', 'amplitude', 'frequency', 'scale', 'roughness'] as const) {
    const { min, max } = CONTROL_LIMITS[key];
    assert.equal(parseSettings(`?${key}=${min}`)[key], min, `${key} minimum`);
    assert.equal(parseSettings(`?${key}=${max}`)[key], max, `${key} maximum`);
    const step = key === 'detail' ? 1 : 1e-6;
    assert.equal(parseSettings(`?${key}=${min - step}`)[key], DEFAULT_SETTINGS[key], `below the ${key} minimum`);
    assert.equal(parseSettings(`?${key}=${max + step}`)[key], DEFAULT_SETTINGS[key], `above the ${key} maximum`);
  }
});
