import assert from 'node:assert/strict';
import test from 'node:test';
import { Generator } from '../src/generator.ts';
import { buildRecipe, graphEdgeCount, PRESETS } from '../src/presets.ts';
import { DEFAULT_SETTINGS, parseSettings, settingsQuery, validateSettings } from '../src/state.ts';
import { CONTROL_LIMITS, MAX_GRAPH_EDGES, MAX_GRAPH_NODES, type GenerationReport, type Settings } from '../src/types.ts';

class FakeWorker {
  onmessage: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  onmessageerror: (() => void) | null = null;
  terminated = false;
  readonly messages: unknown[] = [];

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
    constructor() {
      super();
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
  const report = { schema_version: 1 } as GenerationReport;
  const glb = Uint8Array.of(0x67, 0x6c, 0x54, 0x46).buffer;
  worker.onmessage?.({ data: { type: 'result', id: message.id, report, glb } } as MessageEvent);
}

test('four deterministic presets cover the native graph v1 operation set', () => {
  assert.deepEqual(PRESETS.map(({ id }) => id), ['rock', 'terrain', 'primitives', 'assembly']);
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
  assert.throws(() => validateSettings({ ...DEFAULT_SETTINGS, seed: '01' }), /decimal unsigned 64-bit integer/);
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
