import assert from 'node:assert/strict';
import test from 'node:test';
import { DIAGRAM, describeGraphs, graphCaption, describeOperation, graphDiagram, layoutGraph, operationLabel, recipeGraphs } from '../src/graph.ts';
import { buildRecipe, PRESETS } from '../src/presets.ts';
import { DEFAULT_SETTINGS } from '../src/state.ts';

const rock = {
  schema_version: 1,
  nodes: {
    rugged: { op: 'NoiseDisplace', input: 'sphere', amplitude: 0.18, frequency: 2.4, seed: 0 },
    sphere: { op: 'UvSphere', radius: 1, segments: 32, rings: 16 },
  },
  output: 'rugged',
};

test('layout places each node one column after its deepest input', () => {
  const layout = layoutGraph({
    schema_version: 1,
    nodes: {
      base: { op: 'Cube', size: [1, 1, 1] },
      post: { op: 'Cylinder', radius: 1, depth: 1, segments: 8 },
      raised: { op: 'Transform', input: 'post', translation: [0, 0, 1], rotation_xyz: [0, 0, 0], scale: [1, 1, 1] },
      joined: { op: 'Join', inputs: ['base', 'raised', 'base'] },
    },
    output: 'joined',
  });
  assert.ok(layout);
  const column = Object.fromEntries(layout.nodes.map((node) => [node.id, node.column]));
  assert.deepEqual(column, { base: 0, post: 0, raised: 1, joined: 2 });
  assert.equal(layout.columns, 3);
  assert.deepEqual(layout.nodes.find((node) => node.id === 'joined')?.output, true);
  assert.equal(layout.nodes.filter((node) => node.output).length, 1);
  // Repeated Join inputs draw one edge each, as native validation counts them.
  assert.deepEqual(layout.edges.map(({ from, to }) => `${from}>${to}`), ['post>raised', 'base>joined', 'raised>joined', 'base>joined']);
});

test('layout rows follow node order within a column and never overlap', () => {
  const layout = layoutGraph(rock);
  assert.ok(layout);
  assert.deepEqual(layout.nodes.map(({ id, column, row }) => [id, column, row]), [['sphere', 0, 0], ['rugged', 1, 0]]);
  assert.equal(layout.rows, 1);
  const multi = layoutGraph({ schema_version: 1, nodes: { a: { op: 'Cube' }, b: { op: 'Cube' }, c: { op: 'Join', inputs: ['a', 'b'] } }, output: 'c' });
  assert.ok(multi);
  assert.deepEqual(multi.nodes.map(({ id, column, row }) => [id, column, row]), [['a', 0, 0], ['b', 0, 1], ['c', 1, 0]]);
  assert.equal(multi.rows, 2);
  assert.match(describeGraphs([{ object: 'pair', layout: multi }]), /Cube, Cube, Join shapes \(Join\)/);
});

test('layout rejects graphs that generation would reject', () => {
  assert.equal(layoutGraph({ schema_version: 1, nodes: { a: { op: 'Transform', input: 'missing' } }, output: 'a' }), null);
  assert.equal(layoutGraph({ schema_version: 1, nodes: { a: { op: 'Transform', input: 'b' }, b: { op: 'Transform', input: 'a' } }, output: 'a' }), null);
  assert.equal(layoutGraph({ schema_version: 1, nodes: { a: { op: 'Cube' } }, output: 'z' }), null);
  assert.equal(layoutGraph({ schema_version: 1, nodes: {}, output: 'a' }), null);
  assert.equal(layoutGraph(null), null);
  assert.equal(layoutGraph({ nodes: [], output: 'a' }), null);
  assert.equal(layoutGraph({ nodes: { a: { op: 7 } }, output: 'a' }), null);
  assert.equal(layoutGraph({ nodes: 5, output: 'a' }), null);
  assert.equal(layoutGraph({ nodes: { a: { op: 'Cube' } }, output: 7 }), null);
});

test('recipe graphs keep object order and skip non-graph geometry', () => {
  const recipe = JSON.stringify({
    objects: [
      { name: 'first', geometry: { kind: 'graph', graph: rock } },
      { name: 'mesh', geometry: { kind: 'mesh', mesh: { positions: [], triangles: [] } } },
      { name: 'broken', geometry: { kind: 'graph', graph: { nodes: {}, output: 'x' } } },
      null,
      5,
      { name: 'no geometry' },
      { geometry: { kind: 'graph', graph: rock } },
    ],
  });
  const graphs = recipeGraphs(recipe);
  assert.deepEqual(graphs.map(({ object }) => object), ['first', 'object']);
  assert.equal(graphs[0].layout.nodes.length, 2);
  assert.deepEqual(recipeGraphs('{ not json'), []);
  assert.deepEqual(recipeGraphs('[]'), []);
  assert.deepEqual(recipeGraphs('{"objects":{}}'), []);
});

test('every preset recipe lays out completely', () => {
  for (const preset of PRESETS) {
    const recipe = buildRecipe({ ...DEFAULT_SETTINGS, preset: preset.id });
    const objects = (JSON.parse(recipe) as { objects: unknown[] }).objects;
    assert.equal(recipeGraphs(recipe).length, objects.length, `${preset.id} graphs`);
  }
});

test('operation summaries name the parameters that shape the result', () => {
  assert.equal(describeOperation({ op: 'UvSphere', radius: 1, segments: 32, rings: 16 }), 'radius 1 · 32 segments × 16 rings');
  assert.equal(describeOperation({ op: 'NoiseDisplace', amplitude: 0.18, frequency: 2.4, seed: 3 }), 'relief 0.18 · pattern 2.4 · seed 3');
  assert.equal(describeOperation({ op: 'Cube', size: [1.3, 1.3, 0.5] }), '1.3 × 1.3 × 0.5');
  assert.equal(describeOperation({ op: 'Grid', size: [4, 4], subdivisions: [32, 32] }), '4 × 4 · 32 × 32 cells');
  assert.equal(describeOperation({ op: 'Cylinder', radius: 0.65, depth: 1.6, segments: 32 }), 'radius 0.65 · height 1.6 · 32 sides');
  assert.equal(describeOperation({ op: 'Cone', radius: 0.75, depth: 1.6, segments: 32 }), 'radius 0.75 · height 1.6 · 32 sides');
  assert.equal(describeOperation({ op: 'Join', inputs: ['a', 'b', 'c'] }), 'joins 3 shapes');
  assert.equal(describeOperation({ op: 'Transform', translation: [0, 0, 0.85], rotation_xyz: [0, 0, 0], scale: [1, 1, 1] }), 'move 0, 0, 0.85');
  assert.equal(describeOperation({ op: 'Transform', translation: [0, 0, 0], rotation_xyz: [0, 1.5708, 0], scale: [2, 2, 2] }), 'turn · scale 2');
  assert.equal(describeOperation({ op: 'Transform', translation: [0, 0, 0], rotation_xyz: [0, 0, 0], scale: [1, 1, 1] }), 'unchanged');
  assert.equal(describeOperation({ op: 'Mystery' }), '');
});

test('graph descriptions read each lane in layout order', () => {
  const graphs = recipeGraphs(JSON.stringify({ objects: [{ name: 'rock', geometry: { kind: 'graph', graph: rock } }, { name: 'cube', geometry: { kind: 'graph', graph: { nodes: { c: { op: 'Cube' } }, output: 'c' } } }] }));
  const description = describeGraphs(graphs);
  assert.ok(description.indexOf('Sphere (UvSphere)') < description.indexOf('Surface noise (NoiseDisplace) (final step)'));
  assert.match(description, /cube: Cube \(final step\)/);
  assert.equal(describeGraphs([]), '');
});

test('diagram stacks lanes and joins each edge from source right side to target left side', () => {
  const graphs = recipeGraphs(JSON.stringify({ objects: [
    { name: 'rock', geometry: { kind: 'graph', graph: rock } },
    { name: 'pair', geometry: { kind: 'graph', graph: { nodes: { a: { op: 'Cube' }, b: { op: 'Cube' }, c: { op: 'Join', inputs: ['a', 'b'] } }, output: 'c' } } },
  ] }));
  const { nodeWidth: w, nodeHeight: h, columnGap: gap, rowGap, laneLabel, laneGap } = DIAGRAM;
  const diagram = graphDiagram(graphs);
  assert.equal(diagram.width, 2 * w + gap);
  const rockHeight = laneLabel + h;
  const pairHeight = laneLabel + 2 * h + rowGap;
  assert.equal(diagram.height, rockHeight + laneGap + pairHeight);
  assert.deepEqual(diagram.lanes.map(({ object, top }) => [object, top]), [['rock', 0], ['pair', rockHeight + laneGap]]);
  const pair = diagram.lanes[1];
  assert.deepEqual(pair.nodes.map(({ id, x, y }) => [id, x, y]), [['a', 0, laneLabel], ['b', 0, laneLabel + h + rowGap], ['c', w + gap, laneLabel]]);
  const bend = gap / 2;
  assert.equal(pair.edges[1], `M${w} ${laneLabel + h + rowGap + h / 2} C${w + bend} ${laneLabel + h + rowGap + h / 2} ${w + gap - bend} ${laneLabel + h / 2} ${w + gap} ${laneLabel + h / 2}`);
  assert.deepEqual(graphDiagram([]), { width: 0, height: 0, lanes: [] });
});

test('operation summaries ignore inherited and non-string operation names', () => {
  assert.equal(describeOperation({ op: 'toString' }), '');
  assert.equal(describeOperation({ op: 3 }), '');
  assert.equal(operationLabel('toString'), 'toString');
  assert.equal(operationLabel('hasOwnProperty'), 'hasOwnProperty');
  assert.equal(operationLabel('Transform'), 'Transform');
  assert.equal(describeOperation({ op: 'Cube', size: [1, 'x', Number.POSITIVE_INFINITY] }), '1 × ? × ?');
  assert.equal(describeOperation({ op: 'Transform', translation: [0, 0, 0], rotation_xyz: [0, 0, 0], scale: [1, 2, 3] }), 'scale 1×2×3');
});

test('graph caption counts steps and parts and carries operation IDs for debugging', () => {
  const one = recipeGraphs(JSON.stringify({ objects: [{ name: 'cube', geometry: { kind: 'graph', graph: { nodes: { c: { op: 'Cube' } }, output: 'c' } } }] }));
  const oneCaption = graphCaption(one);
  assert.match(oneCaption.summary, /1 part · 1 step/);
  assert.match(oneCaption.label, /cube: Cube \(final step\)/);
  const two = recipeGraphs(JSON.stringify({ objects: [{ name: 'a', geometry: { kind: 'graph', graph: rock } }, { name: 'b', geometry: { kind: 'graph', graph: rock } }] }));
  assert.match(graphCaption(two).summary, /^2 parts · 4 steps\./);
  assert.match(graphCaption(two).label, /Sphere \(UvSphere\)/);
  assert.deepEqual(graphCaption([]), { summary: 'No build steps to show.', label: 'No build steps available.' });
});
