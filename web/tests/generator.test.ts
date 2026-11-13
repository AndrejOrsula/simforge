import assert from 'node:assert/strict';
import test from 'node:test';
import { Generator } from '../src/generator.ts';
import { MAX_RECIPE_BYTES } from '../src/types.ts';

interface Posted { type: string; id: number; recipe: string; seed: string; wasmUrl: string }

/** Stands in for the module worker: records what it is sent and lets the test answer. */
class FakeWorker {
  static created: FakeWorker[] = [];
  static failPost = false;
  onmessage: ((event: { data: unknown }) => void) | null = null;
  onerror: ((event: { message: string; preventDefault: () => void }) => void) | null = null;
  onmessageerror: (() => void) | null = null;
  posted: Posted[] = [];
  terminated = false;
  readonly name: string;

  constructor(_url: URL, options: { name: string }) {
    this.name = options.name;
    FakeWorker.created.push(this);
  }

  postMessage(message: Posted): void {
    if (FakeWorker.failPost) throw new Error('cannot clone');
    this.posted.push(message);
  }

  terminate(): void { this.terminated = true; }

  reply(data: unknown): void { this.onmessage?.({ data }); }
}

function setup(options: { timeoutMs?: number; name?: string } = {}): Generator {
  FakeWorker.created = [];
  FakeWorker.failPost = false;
  (globalThis as { Worker?: unknown }).Worker = FakeWorker;
  return new Generator({ wasmUrl: 'https://example.invalid/wasm.js', ...options });
}

const worker = (index = 0): FakeWorker => FakeWorker.created[index];
const glb = (): ArrayBuffer => new Uint8Array([1, 2, 3]).buffer;
const REPORT = { schema_version: 1 };

test('a result resolves with the report and the GLB bytes, and the worker is reused', async () => {
  const generator = setup({ name: 'unit' });
  const first = generator.generate('{}', '18446744073709551615');
  assert.equal(worker().name, 'unit', 'the worker carries the configured name');
  assert.deepEqual(worker().posted[0], {
    type: 'generate', id: 1, recipe: '{}', seed: '18446744073709551615', wasmUrl: 'https://example.invalid/wasm.js',
  });
  worker().reply({ type: 'result', id: 1, report: REPORT, glb: glb() });
  const result = await first;
  assert.deepEqual(result.report, REPORT);
  assert.deepEqual([...result.glb], [1, 2, 3]);

  const second = generator.generate('{}', '0');
  assert.equal(FakeWorker.created.length, 1, 'a healthy worker serves the next request');
  assert.equal(worker().posted[1].id, 2, 'request IDs increase');
  worker().reply({ type: 'result', id: 2, report: REPORT, glb: glb() });
  await second;
});

test('the worker name defaults and the timeout must be positive and finite', () => {
  const generator = setup();
  void generator.generate('{}', '0').catch(() => {});
  assert.equal(worker().name, 'simforge-generator');
  generator.dispose();
  for (const timeoutMs of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => new Generator({ timeoutMs }), RangeError, `timeout ${timeoutMs}`);
  }
});

test('invalid input is rejected before any worker starts', async () => {
  const generator = setup();
  const atLimit = 'x'.repeat(MAX_RECIPE_BYTES);
  await assert.rejects(generator.generate(`${atLimit}x`, '0'), RangeError, 'one byte over the recipe limit');
  // Two UTF-8 bytes per character: the limit counts bytes, not characters.
  await assert.rejects(generator.generate('é'.repeat(MAX_RECIPE_BYTES / 2 + 1), '0'), RangeError);
  await assert.rejects(generator.generate(7 as unknown as string, '0'), TypeError);
  for (const seed of ['', '-1', '01', '1.5', '1e3', ' 1', '18446744073709551616', '1'.repeat(21)]) {
    await assert.rejects(generator.generate('{}', seed), RangeError, `seed ${JSON.stringify(seed)}`);
  }
  assert.equal(FakeWorker.created.length, 0, 'no worker was created for invalid input');

  const accepted = generator.generate(atLimit, '0');
  assert.equal(worker().posted.length, 1, 'a recipe exactly at the limit is sent');
  generator.cancel();
  await assert.rejects(accepted, { name: 'AbortError', message: 'Generation cancelled' });
});

test('a worker error rejects, drops the worker, and only a timeout keeps its name', async () => {
  const generator = setup();
  const failed = generator.generate('{}', '0');
  worker().reply({ type: 'error', id: 1, name: 'RangeError', message: 'bad recipe' });
  await assert.rejects(failed, { name: 'Error', message: 'bad recipe' });
  assert.equal(worker().terminated, true, 'a worker that failed is not reused');

  const timedOut = generator.generate('{}', '0');
  assert.equal(FakeWorker.created.length, 2, 'the next request gets a fresh worker');
  worker(1).reply({ type: 'error', id: 2, name: 'TimeoutError', message: 'too slow' });
  await assert.rejects(timedOut, { name: 'TimeoutError', message: 'too slow' });
});

test('an empty or non-buffer GLB is rejected', async () => {
  const generator = setup();
  const empty = generator.generate('{}', '0');
  worker().reply({ type: 'result', id: 1, report: REPORT, glb: new ArrayBuffer(0) });
  await assert.rejects(empty, /empty or invalid GLB/);
  const wrongType = generator.generate('{}', '0');
  worker().reply({ type: 'result', id: 2, report: REPORT, glb: [1, 2, 3] });
  await assert.rejects(wrongType, /empty or invalid GLB/);
});

test('a newer request supersedes the running one and late answers are ignored', async () => {
  const generator = setup();
  const first = generator.generate('{}', '1');
  const second = generator.generate('{}', '2');
  await assert.rejects(first, { name: 'AbortError', message: 'Generation superseded by a newer request' });
  assert.equal(worker(0).terminated, true, 'the superseded worker is terminated');
  assert.equal(FakeWorker.created.length, 2);
  worker(1).reply({ type: 'result', id: 1, report: { stale: true }, glb: glb() });
  worker(1).reply({ type: 'result', id: 2, report: REPORT, glb: glb() });
  assert.deepEqual((await second).report, REPORT, 'the answer with the stale ID was ignored');
  worker(1).reply({ type: 'result', id: 2, report: REPORT, glb: glb() });
  generator.cancel();
});

test('cancel and dispose abort the running request; a disposed generator refuses work', async () => {
  const generator = setup();
  const cancelled = generator.generate('{}', '0');
  generator.cancel();
  await assert.rejects(cancelled, { name: 'AbortError', message: 'Generation cancelled' });
  assert.equal(worker(0).terminated, true);

  const disposed = generator.generate('{}', '0');
  generator.dispose();
  await assert.rejects(disposed, { name: 'AbortError', message: 'Generator disposed during generation' });
  assert.equal(worker(1).terminated, true);
  await assert.rejects(generator.generate('{}', '0'), /has been disposed/);
  assert.equal(FakeWorker.created.length, 2, 'no worker starts after dispose');
});

test('the time limit rejects with a TimeoutError and terminates the worker', async () => {
  const generator = setup({ timeoutMs: 5 });
  await assert.rejects(generator.generate('{}', '0'), {
    name: 'TimeoutError', message: 'Generation exceeded the 5 ms time limit',
  });
  assert.equal(worker().terminated, true);
});

test('worker failures and undecodable messages reject the running request', async () => {
  const generator = setup();
  const crashed = generator.generate('{}', '0');
  let prevented = false;
  worker(0).onerror?.({ message: 'boom', preventDefault: () => { prevented = true; } });
  await assert.rejects(crashed, { message: 'SimForge worker failed: boom' });
  assert.equal(prevented, true, 'the error does not reach the page');

  const silent = generator.generate('{}', '0');
  worker(1).onerror?.({ message: '', preventDefault: () => {} });
  await assert.rejects(silent, { message: 'SimForge worker failed: unknown worker error' });

  const undecodable = generator.generate('{}', '0');
  worker(2).onmessageerror?.();
  await assert.rejects(undecodable, /could not be decoded/);
  assert.equal(worker(2).terminated, true);
});

test('a request that cannot be posted rejects and drops the worker', async () => {
  const generator = setup();
  FakeWorker.failPost = true;
  await assert.rejects(generator.generate('{}', '0'), { message: 'cannot clone' });
  assert.equal(worker().terminated, true);
});

test('without a configured URL the WASM module resolves against the document', async () => {
  FakeWorker.created = [];
  FakeWorker.failPost = false;
  (globalThis as { Worker?: unknown }).Worker = FakeWorker;
  const scope = globalThis as { document?: { baseURI: string } };
  const generator = new Generator();
  await assert.rejects(generator.generate('{}', '0'), /document.baseURI is unavailable/);
  scope.document = { baseURI: 'https://example.invalid/nested/app/' };
  try {
    const pending = generator.generate('{}', '0');
    assert.equal(worker().posted[0].wasmUrl, 'https://example.invalid/nested/app/wasm/simforge_web.js');
    generator.cancel();
    await assert.rejects(pending, { name: 'AbortError' });
  } finally {
    delete scope.document;
  }
});
