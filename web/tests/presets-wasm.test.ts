import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { buildRecipe, PRESETS } from '../src/presets.ts';
import { DEFAULT_SETTINGS } from '../src/state.ts';
import { CONTROL_LIMITS, MAX_OBJECTS, MAX_TRIANGLES, MAX_VERTICES, type AssetReport, type Settings } from '../src/types.ts';

// The real adapter, as built by `npm run build` (CI builds before running unit tests).
const wasmDirectory = new URL('../public/wasm/', import.meta.url);
const built = existsSync(new URL('simforge_web_bg.wasm', wasmDirectory));
const skip = built ? false : 'public/wasm is not built; run npm run build first';

type Adapter = { generate(recipe: string, seed: string): { report_json(): string; free(): void } };

async function adapter(): Promise<Adapter> {
  const module = await import(new URL('simforge_web.js', wasmDirectory).href) as Adapter & { initSync(input: { module: Uint8Array }): unknown };
  module.initSync({ module: readFileSync(new URL('simforge_web_bg.wasm', wasmDirectory)) });
  return module;
}

function generate(wasm: Adapter, settings: Settings): AssetReport {
  const asset = wasm.generate(buildRecipe(settings), settings.seed);
  try {
    return JSON.parse(asset.report_json()) as AssetReport;
  } finally {
    asset.free();
  }
}

test('every preset generates natively within the demo caps at the control extremes', { skip }, async () => {
  const wasm = await adapter();
  const extremes: Partial<Settings>[] = [
    { detail: CONTROL_LIMITS.detail.min, amplitude: CONTROL_LIMITS.amplitude.min, frequency: CONTROL_LIMITS.frequency.min, scale: CONTROL_LIMITS.scale.min },
    { detail: CONTROL_LIMITS.detail.max, amplitude: CONTROL_LIMITS.amplitude.max, frequency: CONTROL_LIMITS.frequency.max, scale: CONTROL_LIMITS.scale.max, seed: CONTROL_LIMITS.seed.max },
  ];
  for (const preset of PRESETS) {
    for (const extreme of extremes) {
      const report = generate(wasm, { ...DEFAULT_SETTINGS, ...preset.look, ...extreme, preset: preset.id });
      assert.ok(report.stats.objects >= 1 && report.stats.objects <= MAX_OBJECTS, `${preset.id} objects`);
      assert.ok(report.stats.vertices > 0 && report.stats.vertices <= MAX_VERTICES, `${preset.id} vertices ${report.stats.vertices}`);
      assert.ok(report.stats.triangles > 0 && report.stats.triangles <= MAX_TRIANGLES, `${preset.id} triangles ${report.stats.triangles}`);
      assert.equal(report.quality.length, report.stats.objects);
    }
  }
});

test('seeded presets change shape with the seed and replay exactly', { skip }, async () => {
  const wasm = await adapter();
  for (const preset of PRESETS.filter(({ id }) => ['rock', 'asteroid', 'boulders', 'rover', 'terrain'].includes(id))) {
    const settings = { ...DEFAULT_SETTINGS, ...preset.look, preset: preset.id };
    const first = generate(wasm, { ...settings, seed: '7' });
    assert.deepEqual(generate(wasm, { ...settings, seed: '7' }).scene, first.scene, `${preset.id} replays`);
    assert.notDeepEqual(generate(wasm, { ...settings, seed: '8' }).scene, first.scene, `${preset.id} varies with the seed`);
  }
});
