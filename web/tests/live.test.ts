import assert from 'node:assert/strict';
import test from 'node:test';
import { formatDuration, LiveUpdates, readFlag, writeFlag } from '../src/live.ts';

function fakeClock() {
  let now = 0;
  let next = 1;
  const timers = new Map<number, { at: number; run: () => void }>();
  return {
    setTimer: (run: () => void, delay: number): number => { const id = next++; timers.set(id, { at: now + delay, run }); return id; },
    clearTimer: (id: number): void => { timers.delete(id); },
    advance(ms: number): void {
      now += ms;
      for (const [id, timer] of [...timers].sort((a, b) => a[1].at - b[1].at)) {
        if (timer.at <= now && timers.delete(id)) timer.run();
      }
    },
    pending: (): number => timers.size,
  };
}

test('live updates wait for input to pause, then start one generation', () => {
  const clock = fakeClock();
  let starts = 0;
  const live = new LiveUpdates({ delayMs: 100, busy: () => false, start: () => { starts += 1; }, ...clock });
  live.request();
  clock.advance(60);
  live.request();
  clock.advance(60);
  assert.equal(starts, 0, 'a new request restarts the pause');
  clock.advance(40);
  assert.equal(starts, 1);
  clock.advance(1000);
  assert.equal(starts, 1);
});

test('requests during a generation coalesce into one follow-up when it settles', () => {
  const clock = fakeClock();
  let busy = false;
  let starts = 0;
  const live = new LiveUpdates({ delayMs: 10, busy: () => busy, start: () => { starts += 1; busy = true; }, ...clock });
  live.request();
  clock.advance(10);
  assert.equal(starts, 1);
  live.request();
  clock.advance(10);
  live.request();
  clock.advance(10);
  assert.equal(starts, 1, 'nothing starts while busy');
  busy = false;
  live.settled();
  assert.equal(starts, 1, 'the follow-up still waits for the pause');
  clock.advance(10);
  assert.equal(starts, 2, 'exactly one follow-up for many requests');
  busy = false;
  live.settled();
  clock.advance(100);
  assert.equal(starts, 2, 'settling without a pending request starts nothing');
});

test('cancel drops a scheduled and a pending update', () => {
  const clock = fakeClock();
  let busy = false;
  let starts = 0;
  const live = new LiveUpdates({ delayMs: 10, busy: () => busy, start: () => { starts += 1; }, ...clock });
  live.request();
  live.cancel();
  clock.advance(50);
  assert.equal(starts, 0);
  assert.equal(clock.pending(), 0);
  busy = true;
  live.request();
  clock.advance(10);
  live.cancel();
  busy = false;
  live.settled();
  clock.advance(50);
  assert.equal(starts, 0);
});

test('stored flags fall back when storage is missing, throws, or holds anything else', () => {
  const store = new Map<string, string>();
  const storage = { getItem: (key: string) => store.get(key) ?? null, setItem: (key: string, value: string) => { store.set(key, value); } };
  assert.equal(readFlag(storage, 'live', true), true);
  writeFlag(storage, 'live', false);
  assert.equal(store.get('live'), '0');
  assert.equal(readFlag(storage, 'live', true), false);
  writeFlag(storage, 'live', true);
  assert.equal(readFlag(storage, 'live', false), true);
  store.set('live', 'yes');
  assert.equal(readFlag(storage, 'live', false), false);
  assert.equal(readFlag(storage, 'live', true), true);
  const throwing = { getItem: (): string => { throw new Error('denied'); }, setItem: (): void => { throw new Error('denied'); } };
  assert.equal(readFlag(throwing, 'live', true), true);
  assert.doesNotThrow(() => writeFlag(throwing, 'live', true));
  assert.equal(readFlag(null, 'live', false), false);
  assert.doesNotThrow(() => writeFlag(null, 'live', true));
});

test('durations read as milliseconds below a second and seconds above', () => {
  assert.equal(formatDuration(0.4), '<1 ms');
  assert.equal(formatDuration(1), '1 ms');
  assert.equal(formatDuration(12.6), '13 ms');
  assert.equal(formatDuration(999.4), '999 ms');
  assert.equal(formatDuration(999.5), '1.0 s', 'a time that would round to 1000 ms reads in seconds');
  assert.equal(formatDuration(1000), '1.0 s');
  assert.equal(formatDuration(2345), '2.3 s');
});
