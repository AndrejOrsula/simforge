import assert from 'node:assert/strict';
import test from 'node:test';
import { neighborSeeds, SeedVariations } from '../src/variations.ts';

test('neighbouring seeds follow the current one and wrap at the unsigned 64-bit limit', () => {
  assert.deepEqual(neighborSeeds('0', 4), ['1', '2', '3', '4']);
  assert.deepEqual(neighborSeeds('41', 2), ['42', '43']);
  assert.deepEqual(neighborSeeds('18446744073709551614', 3), ['18446744073709551615', '0', '1']);
  assert.deepEqual(neighborSeeds('7', 0), []);
});

interface Call { recipe: string; seed: string; resolve: (scene: string) => void; reject: (error: Error) => void }

function harness() {
  const calls: Call[] = [];
  const events: string[] = [];
  let cancels = 0;
  const variations = new SeedVariations<string>({
    generate: (recipe, seed) => new Promise((resolve, reject) => calls.push({ recipe, seed, resolve, reject })),
    render: (scene) => `img:${scene}`,
    cancel: () => { cancels += 1; },
    show: (index, seed, image) => events.push(`show ${index} ${seed} ${image}`),
    fail: (index, seed) => events.push(`fail ${index} ${seed}`),
  });
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  return { calls, events, variations, settle, cancels: () => cancels };
}

test('variations generate one seed at a time and show each as it arrives', async () => {
  const { calls, events, variations, settle } = harness();
  const done = variations.refresh('recipe', ['5', '6']);
  assert.equal(calls.length, 1, 'only the first seed starts');
  assert.deepEqual([calls[0].recipe, calls[0].seed], ['recipe', '5']);
  calls[0].resolve('a');
  await settle();
  assert.deepEqual(events, ['show 0 5 img:a']);
  assert.equal(calls.length, 2);
  calls[1].reject(new Error('too large'));
  await done;
  assert.deepEqual(events, ['show 0 5 img:a', 'fail 1 6'], 'a failed seed is reported and the strip continues');
});

test('a finished strip is idle: stopping it later cancels nothing', async () => {
  const { calls, variations, cancels } = harness();
  const done = variations.refresh('recipe', ['5']);
  calls[0].resolve('a');
  await done;
  variations.stop();
  assert.equal(cancels(), 0, 'no generation is in flight after the last seed');
});

test('a new refresh cancels the running one and drops its late results', async () => {
  const { calls, events, variations, settle, cancels } = harness();
  const first = variations.refresh('old', ['1', '2']);
  const second = variations.refresh('new', ['9']);
  assert.equal(cancels(), 1, 'the running generation is cancelled');
  calls[0].resolve('stale');
  await first;
  assert.deepEqual(events, [], 'a superseded result is never shown');
  assert.equal(calls.length, 2);
  assert.deepEqual([calls[1].recipe, calls[1].seed], ['new', '9']);
  calls[1].resolve('fresh');
  await second;
  await settle();
  assert.deepEqual(events, ['show 0 9 img:fresh']);
});

test('stop cancels only while busy and silences the rest of the strip', async () => {
  const { calls, events, variations, cancels } = harness();
  variations.stop();
  assert.equal(cancels(), 0, 'nothing to cancel when idle');
  const run = variations.refresh('r', ['1', '2']);
  variations.stop();
  assert.equal(cancels(), 1);
  calls[0].reject(Object.assign(new Error('cancelled'), { name: 'AbortError' }));
  await run;
  assert.deepEqual(events, []);
  assert.equal(calls.length, 1, 'no further seeds start after stop');
  await variations.refresh('r', []);
  assert.equal(cancels(), 1, 'an empty refresh finishes without cancelling');
});
