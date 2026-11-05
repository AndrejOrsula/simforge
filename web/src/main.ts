import { PRESETS, buildRecipe, selectPreset } from './presets';
import { parseSettings, settingsQuery, validateSettings } from './state';
import { MAX_RECIPE_BYTES, type AssetReport, type GenerationResult, type MeshQuality, type ObjectQualityReport, type Scene, type Settings } from './types';
import { Generator } from './generator';
import { createThumbnailer, createViewer, type Thumbnailer, type Viewer } from './viewer';
import { neighborSeeds, SeedVariations } from './variations';
import { graphCaption, recipeGraphs } from './graph';
import { renderGraphs } from './graph-view';
import { formatDuration, LiveUpdates, readFlag, writeFlag, type FlagStorage } from './live';

const byId = <T extends HTMLElement>(id: string): T => {
  const element = document.getElementById(id);
  if (!element) throw new Error(`Missing page element: ${id}`);
  return element as T;
};

const canvas = byId<HTMLCanvasElement>('asset-canvas');
const status = byId<HTMLParagraphElement>('generation-status');
const message = byId<HTMLDivElement>('preview-message');
const generateButton = byId<HTMLButtonElement>('generate-button');
const cancelButton = byId<HTMLButtonElement>('cancel-button');
const editor = byId<HTMLTextAreaElement>('recipe-editor');
const recipeError = byId<HTMLParagraphElement>('recipe-error');
const recipeHelp = byId<HTMLParagraphElement>('recipe-help');
const shareButton = byId<HTMLButtonElement>('share-button');
const shareNote = byId<HTMLParagraphElement>('share-note');
const seedInput = byId<HTMLInputElement>('seed-input');
const seedHelp = byId<HTMLElement>('seed-help');
const downloadGlbButton = byId<HTMLButtonElement>('download-glb');
const downloadRecipeButton = byId<HTMLButtonElement>('download-recipe');
const presetList = byId<HTMLDivElement>('preset-list');
const qualityList = byId<HTMLDivElement>('quality-list');
const statsGrid = byId<HTMLDivElement>('stats-grid');
const inspector = byId<HTMLDetailsElement>('inspector');
const graphView = byId<HTMLDivElement>('graph-view');
const graphSummary = byId<HTMLParagraphElement>('graph-summary');

const generator = new Generator();
const variationGenerator = new Generator({ name: 'simforge-variations' });
const variationSection = byId<HTMLElement>('variations');
const variationList = byId<HTMLUListElement>('variation-list');
const VARIATION_COUNT = 6;
let thumbnailer: Thumbnailer | null = null;
let settings: Settings = parseSettings(window.location.search);
let viewer: Viewer | null = null;
let lastResult: GenerationResult | null = null;
let lastResultRecipe: string | null = null;
let active = false;
let runId = 0;
let customRecipe = false;
let recipeText = buildRecipe(settings);
let objectName = 'Asset';
let gridVisible = true;
let wireframeVisible = false;
// Turntable spin starts on, except for visitors who ask for reduced motion.
let spinning = !(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false);
const spinButton = byId<HTMLButtonElement>('spin-toggle');
const liveButton = byId<HTMLButtonElement>('live-toggle');
const LIVE_KEY = 'simforge-live';

function preferences(): FlagStorage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

// Live mode regenerates once input pauses; it stays on unless the visitor turned it off.
let liveEnabled = readFlag(preferences(), LIVE_KEY, true);
const live = new LiveUpdates({
  delayMs: 220,
  busy: () => active,
  start: () => {
    if (liveEnabled && !customRecipe) void generate(buildRecipe(settings), { ...settings }, false);
  },
  setTimer: (run, delay) => window.setTimeout(run, delay),
  clearTimer: (id) => window.clearTimeout(id),
});

function describeSettings(value: Settings): string {
  return PRESETS.find((preset) => preset.id === value.preset)?.title ?? 'Asset';
}

function setStatus(text: string, state: 'idle' | 'working' | 'error' = 'idle'): void {
  status.textContent = text;
  status.dataset.state = state;
}

function setShareAvailability(): void {
  shareButton.disabled = customRecipe;
  shareButton.title = customRecipe ? 'Custom recipe links are not supported. Download the recipe JSON to share it.' : 'Copy a link to this preset and its controls.';
  shareNote.textContent = customRecipe
    ? 'Custom recipe links are not supported. Download the recipe JSON to share this asset.'
    : 'Copies a link to the current preset and controls.';
}

function updateQuery(): void {
  if (customRecipe) return;
  const next = `${window.location.pathname}?${settingsQuery(settings)}${window.location.hash}`;
  window.history.replaceState(window.history.state, '', next);
}

function syncControls(): void {
  seedInput.value = settings.seed;
  byId<HTMLInputElement>('detail-input').value = String(settings.detail);
  byId<HTMLOutputElement>('detail-value').value = `${settings.detail} / 5`;
  byId<HTMLInputElement>('amplitude-input').value = String(settings.amplitude);
  byId<HTMLOutputElement>('amplitude-value').value = settings.amplitude.toFixed(2);
  byId<HTMLInputElement>('frequency-input').value = String(settings.frequency);
  byId<HTMLOutputElement>('frequency-value').value = settings.frequency.toFixed(1);
  byId<HTMLInputElement>('scale-input').value = String(settings.scale);
  byId<HTMLOutputElement>('scale-value').value = `${settings.scale.toFixed(2)}×`;
  byId<HTMLInputElement>('color-input').value = settings.color;
  byId<HTMLOutputElement>('color-value').value = settings.color.toLowerCase();
  byId<HTMLInputElement>('roughness-input').value = String(settings.roughness);
  byId<HTMLOutputElement>('roughness-value').value = settings.roughness.toFixed(2);
  seedHelp.hidden = true;
  seedInput.removeAttribute('aria-invalid');
  for (const button of presetList.querySelectorAll<HTMLButtonElement>('[data-preset]')) {
    button.setAttribute('aria-pressed', String(button.dataset.preset === settings.preset));
  }
  if (!lastResult) {
    byId<HTMLParagraphElement>('asset-title').textContent = `${describeSettings(settings)} study`;
  }
}

function installPresets(): void {
  presetList.replaceChildren();
  for (const preset of PRESETS) {
    const button = document.createElement('button');
    button.className = 'preset-option';
    button.type = 'button';
    button.dataset.preset = preset.id;
    button.setAttribute('aria-pressed', 'false');
    const title = document.createElement('strong');
    title.textContent = preset.title;
    const description = document.createElement('span');
    description.textContent = preset.description;
    button.append(title, description);
    button.addEventListener('click', () => {
      customRecipe = false;
      changeSettings(selectPreset(settings, preset.id));
    });
    presetList.append(button);
  }
}

function refreshRecipeForSettings(): void {
  if (customRecipe) return;
  try {
    recipeText = buildRecipe(settings);
    editor.value = JSON.stringify(JSON.parse(recipeText) as unknown, null, 2);
    recipeError.hidden = true;
    recipeHelp.textContent = 'Edit the recipe, then apply it to generate a new preview. Invalid JSON stays here so you can correct it.';
  } catch (error) {
    setRecipeError(error);
  }
}

function stopObsoleteRun(reason: string): void {
  live.cancel();
  if (!active) return;
  runId += 1;
  active = false;
  generator.cancel();
  cancelButton.hidden = true;
  generateButton.disabled = false;
  setStatus(reason);
}

function changeSettings(next: Settings): void {
  try {
    settings = validateSettings(next);
    syncControls();
    refreshRecipeForSettings();
    updateQuery();
    if (liveEnabled && !customRecipe) {
      setStatus('Updating the preview…', 'working');
      live.request();
    } else {
      stopObsoleteRun('Settings changed. Generate to update the preview; the last valid mesh is kept.');
      describeDraft();
    }
    setShareAvailability();
  } catch (error) {
    setRecipeError(error);
  }
}

function describeDraft(): void {
  if (customRecipe) setStatus('Custom recipe and last mesh kept. Seed applies on generate; download JSON to share.');
  else setStatus(lastResult ? 'Settings changed. Generate to update the preview; the last valid mesh is kept.' : 'Ready to generate this recipe.');
}

function setLive(enabled: boolean): void {
  liveEnabled = enabled;
  liveButton.setAttribute('aria-pressed', String(enabled));
  writeFlag(preferences(), LIVE_KEY, enabled);
  const stale = !customRecipe && lastResultRecipe !== recipeText;
  if (enabled && stale) {
    setStatus('Updating the preview…', 'working');
    live.request();
  } else if (!enabled) {
    live.cancel();
    if (!active && stale) describeDraft();
  }
}

function currentSeedForGeneration(): string | null {
  try {
    const next = validateSettings({ ...settings, seed: seedInput.value.trim() });
    if (next.seed !== settings.seed) changeSettings(next);
    seedHelp.hidden = true;
    seedInput.removeAttribute('aria-invalid');
    return next.seed;
  } catch (error) {
    seedHelp.textContent = error instanceof Error ? error.message : String(error);
    seedHelp.hidden = false;
    seedInput.setAttribute('aria-invalid', 'true');
    setStatus('Correct the seed before generating.', 'error');
    seedInput.focus();
    return null;
  }
}

function setRecipeError(error: unknown): void {
  recipeError.textContent = error instanceof Error ? error.message : String(error);
  recipeError.hidden = false;
  inspector.open = true;
}

function clearRecipeError(): void {
  recipeError.textContent = '';
  recipeError.hidden = true;
}

function describeRunSuccess(result: GenerationResult, snapshot: Settings): string {
  if (customRecipe) return `Custom recipe generated · seed ${result.report.seed}`;
  if (JSON.stringify(snapshot) !== JSON.stringify(settings)) return `Generated ${describeSettings(snapshot)} · current settings have changed`;
  return `Generated ${describeSettings(snapshot)} · seed ${result.report.seed}`;
}

function formatCount(value: number): string {
  return new Intl.NumberFormat().format(value);
}

function safeNumber(value: number | null, digits = 2): string {
  return value === null || !Number.isFinite(value) ? '—' : value.toLocaleString(undefined, { maximumFractionDigits: digits });
}

function displayBounds(bounds: AssetReport['stats']['bounds']): string {
  if (!bounds || bounds.min.length < 3 || bounds.max.length < 3) return 'Bounds unavailable';
  const axis = ['X', 'Y', 'Z'];
  return axis.map((label, index) => `${label} ${safeNumber(bounds.min[index])}…${safeNumber(bounds.max[index])}`).join('   ');
}

function stat(label: string, value: string, detail?: string): HTMLDivElement {
  const cell = document.createElement('div');
  cell.className = 'stat-cell';
  const name = document.createElement('span');
  name.textContent = label;
  const count = document.createElement('strong');
  count.textContent = value;
  cell.append(name, count);
  if (detail) {
    const note = document.createElement('small');
    note.textContent = detail;
    cell.append(note);
  }
  return cell;
}

function qualityInterpretation(metrics: MeshQuality, isTerrain: boolean): string {
  const notes: string[] = [];
  if (metrics.boundary_edges > 0) {
    notes.push(isTerrain ? 'Boundary edges are expected on an open terrain surface.' : 'Boundary edges mark open edges in this surface.');
  }
  if (metrics.nonmanifold_edges > 0) notes.push('Nonmanifold edges have more than two incident faces.');
  if (metrics.inconsistent_winding_edges > 0) notes.push('Winding conflicts have two faces traversing a shared edge in the same direction.');
  if (metrics.degenerate_triangles > 0) notes.push('Degenerate triangles are excluded from topology and area calculations.');
  if (metrics.isolated_vertices > 0) notes.push('Isolated vertices are unused by all triangle indices.');
  if (!notes.length) return 'No boundary, nonmanifold, winding, degenerate, or isolated-index findings.';
  return notes.join(' ');
}

function qualityCard(entry: ObjectQualityReport, isTerrain: boolean): HTMLElement {
  const metrics = entry.metrics;
  const card = document.createElement('article');
  card.className = 'quality-object';
  const heading = document.createElement('h3');
  heading.textContent = entry.object_name;
  const values = document.createElement('div');
  values.className = 'quality-values';
  const fields: [string, string][] = [
    ['Unique edges', formatCount(metrics.unique_edges)],
    ['Boundary edges', formatCount(metrics.boundary_edges)],
    ['Nonmanifold', formatCount(metrics.nonmanifold_edges)],
    ['Winding conflicts', formatCount(metrics.inconsistent_winding_edges)],
    ['Edge-connected components', formatCount(metrics.connected_components)],
    ['Degenerate faces', formatCount(metrics.degenerate_triangles)],
    ['Isolated vertices', formatCount(metrics.isolated_vertices)],
    ['Surface area', `${safeNumber(metrics.surface_area)} m²`],
    ['Signed volume', metrics.signed_volume === null ? 'Unavailable' : `${safeNumber(metrics.signed_volume)} m³`],
  ];
  for (const [label, value] of fields) {
    const row = document.createElement('div');
    const name = document.createElement('span');
    name.textContent = label;
    const count = document.createElement('strong');
    count.textContent = value;
    row.append(name, count);
    values.append(row);
  }
  const note = document.createElement('p');
  note.className = 'quality-interpretation';
  note.textContent = qualityInterpretation(metrics, isTerrain);
  card.append(heading, values, note);
  return card;
}

function updateReport(report: AssetReport, snapshot: Settings, custom: boolean): void {
  const counts = `${formatCount(report.stats.objects)} object${report.stats.objects === 1 ? '' : 's'} · ${formatCount(report.stats.vertices)} vertices · ${formatCount(report.stats.triangles)} triangles`;
  byId<HTMLElement>('summary-counts').textContent = counts;
  const hash = report.recipe_hash.length > 16 ? `${report.recipe_hash.slice(0, 12)}…${report.recipe_hash.slice(-4)}` : report.recipe_hash;
  statsGrid.replaceChildren(
    stat('Objects', formatCount(report.stats.objects)),
    stat('Vertices', formatCount(report.stats.vertices)),
    stat('Triangles', formatCount(report.stats.triangles)),
    stat('Bounds · X/Y/Z', report.stats.bounds ? 'Available' : 'Unavailable', report.stats.bounds ? displayBounds(report.stats.bounds) : undefined),
    stat('Recipe hash', hash, 'Canonical recipe identity'),
    stat('Seed', report.seed, 'Native generation seed'),
  );
  const isTerrain = snapshot.preset === 'terrain';
  qualityList.replaceChildren(...report.quality.map((entry) => qualityCard(entry, isTerrain)));
  byId<HTMLElement>('quality-badge').textContent = report.quality.length ? `${report.quality.length} object${report.quality.length === 1 ? '' : 's'} checked` : 'No objects';
  byId<HTMLElement>('quality-badge').dataset.state = report.quality.length ? 'good' : '';
  byId<HTMLParagraphElement>('quality-note').textContent = `Counts use triangle indices; coincident positions are not welded. Open boundaries can be expected for surface terrain. Signed volume requires a closed, consistently wound manifold without degenerate faces. Bounds: ${displayBounds(report.stats.bounds)}.`;
  byId<HTMLParagraphElement>('asset-title').textContent = custom ? 'Custom recipe' : `${describeSettings(snapshot)} study`;
}

/** Draws the graphs of the recipe that produced the shown result, never a draft. */
function showRecipeGraph(source: string): void {
  const graphs = recipeGraphs(source);
  renderGraphs(graphView, graphs);
  const caption = graphCaption(graphs);
  graphSummary.textContent = caption.summary;
  graphView.setAttribute('aria-label', caption.label);
}

function refreshDownloadState(): void {
  downloadGlbButton.disabled = !lastResult;
  downloadRecipeButton.disabled = !lastResultRecipe;
}

function saveBlob(blob: Blob, name: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function filenameStem(value: string): string {
  return value.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'simforge-asset';
}

function applyScene(scene: AssetReport['scene']): void {
  // Keep the original WebGL startup diagnosis and its retry action visible.
  // Generation reports and downloads remain useful without a renderer.
  if (!viewer) return;
  viewer.setScene(scene);
  viewer.setWireframe(wireframeVisible);
  viewer.setGrid(gridVisible);
  message.hidden = true;
}

const variations = new SeedVariations<Scene>({
  generate: async (recipe, seed) => (await variationGenerator.generate(recipe, seed)).report.scene,
  render: (scene) => {
    if (!thumbnailer) throw new Error('Thumbnails need WebGL 2.');
    return thumbnailer.render(scene);
  },
  cancel: () => variationGenerator.cancel(),
  show: (index, seed, image) => {
    const button = variationButtons()[index];
    if (!button) return;
    button.querySelector('img')?.setAttribute('src', image);
    button.disabled = false;
    button.setAttribute('aria-label', `Use seed ${seed}`);
  },
  fail: (index, seed) => {
    const button = variationButtons()[index];
    if (!button) return;
    button.classList.add('is-failed');
    button.setAttribute('aria-label', `Seed ${seed} could not be generated`);
  },
});

function variationButtons(): HTMLButtonElement[] {
  return [...variationList.querySelectorAll<HTMLButtonElement>('button.variation')];
}

function variationItem(seed: string): HTMLLIElement {
  const item = document.createElement('li');
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'variation';
  button.disabled = true;
  button.dataset.seed = seed;
  button.setAttribute('aria-label', `Seed ${seed}, generating`);
  const image = document.createElement('img');
  image.alt = '';
  image.width = 240;
  image.height = 180;
  const label = document.createElement('span');
  label.className = 'variation-seed';
  label.textContent = `seed ${seed}`;
  button.append(image, label);
  button.addEventListener('click', () => adoptSeed(seed));
  item.append(button);
  return item;
}

/** Restarts the strip for the recipe and seed of the latest result; hidden where WebGL cannot draw thumbnails. */
function refreshVariations(source: string, seed: string): void {
  if (!thumbnailer) {
    try {
      thumbnailer = createThumbnailer(240, 180);
    } catch {
      variationSection.hidden = true;
      return;
    }
  }
  const seeds = neighborSeeds(seed, VARIATION_COUNT);
  variationList.replaceChildren(...seeds.map(variationItem));
  void variations.refresh(source, seeds);
}

function adoptSeed(seed: string): void {
  changeSettings({ ...settings, seed });
  void generate(customRecipe ? editor.value : buildRecipe(settings), { ...settings }, customRecipe);
}

async function generate(source: string, snapshot: Settings, custom: boolean): Promise<void> {
  const bytes = new TextEncoder().encode(source).byteLength;
  if (bytes > MAX_RECIPE_BYTES) {
    setRecipeError(new RangeError(`Recipe exceeds the ${MAX_RECIPE_BYTES.toLocaleString()} byte limit.`));
    setStatus('Recipe is too large to generate.', 'error');
    return;
  }
  stopObsoleteRun('Previous generation replaced.');
  // The preview gets the CPU first; the strip restarts after a successful run.
  variations.stop();
  const thisRun = ++runId;
  active = true;
  customRecipe = custom;
  recipeText = source;
  setShareAvailability();
  clearRecipeError();
  generateButton.disabled = true;
  cancelButton.hidden = false;
  setStatus(lastResult ? 'Generating… the last valid mesh stays visible.' : 'Generating the first mesh…', 'working');
  const started = performance.now();
  try {
    const result = await generator.generate(source, snapshot.seed);
    const elapsed = performance.now() - started;
    if (thisRun !== runId) return;
    lastResult = result;
    lastResultRecipe = source;
    objectName = custom ? `simforge-custom-seed-${snapshot.seed}` : `simforge-${snapshot.preset}-seed-${snapshot.seed}`;
    updateReport(result.report, snapshot, custom);
    showRecipeGraph(source);
    refreshDownloadState();
    try {
      applyScene(result.report.scene);
    } catch (error) {
      showViewerError(error);
    }
    if (custom) {
      try {
        editor.value = JSON.stringify(JSON.parse(source) as unknown, null, 2);
        recipeText = editor.value;
      } catch {
        // The worker accepted the source; retain its exact text if it is not JSON formatable.
      }
    }
    setStatus(`${describeRunSuccess(result, snapshot)} · ${formatDuration(elapsed)}`);
    refreshVariations(source, snapshot.seed);
  } catch (error) {
    if (thisRun !== runId) return;
    const name = error instanceof Error ? error.name : '';
    if (name !== 'AbortError') {
      const detail = error instanceof Error ? error.message : String(error);
      setStatus(`Generation failed; last valid mesh kept. ${detail}`, 'error');
      if (custom) setRecipeError(error);
    }
  } finally {
    if (thisRun === runId) {
      active = false;
      generateButton.disabled = false;
      cancelButton.hidden = true;
      live.settled();
    }
  }
}

function wireRange(id: string, key: 'detail' | 'amplitude' | 'frequency' | 'scale' | 'roughness'): void {
  const input = byId<HTMLInputElement>(id);
  input.addEventListener('input', () => {
    const value = key === 'detail' ? Number.parseInt(input.value, 10) : Number(input.value);
    changeSettings({ ...settings, [key]: value });
  });
}

function initializeViewer(): void {
  try {
    viewer?.dispose();
    viewer = createViewer(canvas);
    viewer.setGrid(gridVisible);
    viewer.setWireframe(wireframeVisible);
    viewer.setSpin(spinning);
    if (lastResult) viewer.setScene(lastResult.report.scene);
    message.hidden = true;
  } catch (error) {
    const failedViewer = viewer;
    viewer = null;
    failedViewer?.dispose();
    showViewerError(error);
  }
}

canvas.addEventListener('simforge-viewer-error', (event) => {
  const detail = (event as CustomEvent<{ message?: string }>).detail;
  showViewerError(detail?.message ?? 'The preview stopped responding. Your generated data is still available.');
});
canvas.addEventListener('simforge-viewer-spin', () => setSpinning(false));
canvas.addEventListener('simforge-viewer-restored', () => {
  message.hidden = true;
});

function setSpinning(enabled: boolean): void {
  spinning = enabled;
  spinButton.setAttribute('aria-pressed', String(enabled));
  viewer?.setSpin(enabled);
}

function showViewerError(error: unknown): void {
  const text = error instanceof Error ? error.message : String(error);
  message.replaceChildren();
  const description = document.createElement('p');
  description.textContent = text;
  const retry = document.createElement('button');
  retry.type = 'button';
  retry.className = 'button button-quiet';
  retry.textContent = 'Retry preview';
  retry.addEventListener('click', initializeViewer);
  message.append(description, retry);
  message.hidden = false;
}

installPresets();
spinButton.setAttribute('aria-pressed', String(spinning));
liveButton.setAttribute('aria-pressed', String(liveEnabled));
syncControls();
editor.value = JSON.stringify(JSON.parse(recipeText) as unknown, null, 2);
setShareAvailability();
initializeViewer();
refreshDownloadState();

wireRange('detail-input', 'detail');
wireRange('amplitude-input', 'amplitude');
wireRange('frequency-input', 'frequency');
wireRange('scale-input', 'scale');
wireRange('roughness-input', 'roughness');

seedInput.addEventListener('change', () => {
  try {
    const next = validateSettings({ ...settings, seed: seedInput.value.trim() });
    changeSettings(next);
  } catch (error) {
    seedHelp.textContent = error instanceof Error ? error.message : String(error);
    seedHelp.hidden = false;
    seedInput.setAttribute('aria-invalid', 'true');
    setStatus('Seed is invalid. Correct it before generating.', 'error');
  }
});
seedInput.addEventListener('keydown', (event) => {
  if (event.key === 'Enter') {
    event.preventDefault();
    seedInput.blur();
  }
});
byId<HTMLButtonElement>('random-seed').addEventListener('click', () => {
  const values = new Uint32Array(2);
  if (window.crypto?.getRandomValues) window.crypto.getRandomValues(values);
  else { values[0] = Math.floor(Math.random() * 0x1_0000_0000); values[1] = Math.floor(Math.random() * 0x1_0000_0000); }
  const random = ((BigInt(values[0]) << 32n) | BigInt(values[1])).toString();
  changeSettings({ ...settings, seed: random });
});
byId<HTMLInputElement>('color-input').addEventListener('input', (event) => changeSettings({ ...settings, color: (event.currentTarget as HTMLInputElement).value }));
byId<HTMLButtonElement>('generate-button').addEventListener('click', () => {
  const seed = currentSeedForGeneration();
  if (seed === null) return;
  const source = customRecipe ? editor.value : buildRecipe(settings);
  void generate(source, { ...settings, seed }, customRecipe);
});
cancelButton.addEventListener('click', () => {
  live.cancel();
  if (!active) return;
  runId += 1;
  active = false;
  generator.cancel();
  generateButton.disabled = false;
  cancelButton.hidden = true;
  setStatus('Generation cancelled. The last valid mesh is kept.');
});

editor.addEventListener('input', () => {
  customRecipe = true;
  stopObsoleteRun('Recipe edited. Apply it to generate; the last valid mesh is kept.');
  setStatus('Recipe edited; last mesh kept. Apply to generate. Custom links unavailable; download JSON to share.');
  setShareAvailability();
  clearRecipeError();
});
byId<HTMLButtonElement>('apply-recipe').addEventListener('click', () => {
  const seed = currentSeedForGeneration();
  if (seed === null) return;
  const source = editor.value;
  try {
    if (new TextEncoder().encode(source).byteLength > MAX_RECIPE_BYTES) throw new RangeError(`Recipe exceeds the ${MAX_RECIPE_BYTES.toLocaleString()} byte limit.`);
    const parsed: unknown = JSON.parse(source);
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) throw new TypeError('Recipe must be a JSON object.');
    clearRecipeError();
    recipeText = source;
    customRecipe = true;
    setShareAvailability();
    void generate(source, { ...settings, seed }, true);
  } catch (error) {
    setRecipeError(error);
    setStatus('Recipe could not be applied.', 'error');
  }
});

byId<HTMLButtonElement>('wireframe-toggle').addEventListener('click', (event) => {
  wireframeVisible = !wireframeVisible;
  const button = event.currentTarget as HTMLButtonElement;
  button.setAttribute('aria-pressed', String(wireframeVisible));
  viewer?.setWireframe(wireframeVisible);
});
byId<HTMLButtonElement>('grid-toggle').addEventListener('click', (event) => {
  gridVisible = !gridVisible;
  const button = event.currentTarget as HTMLButtonElement;
  button.setAttribute('aria-pressed', String(gridVisible));
  viewer?.setGrid(gridVisible);
});
byId<HTMLButtonElement>('fit-button').addEventListener('click', () => viewer?.fit());
spinButton.addEventListener('click', () => setSpinning(!spinning));
liveButton.addEventListener('click', () => setLive(!liveEnabled));

downloadGlbButton.addEventListener('click', () => {
  if (!lastResult) return;
  const bytes = lastResult.glb.slice();
  saveBlob(new Blob([bytes.buffer as ArrayBuffer], { type: 'model/gltf-binary' }), `${filenameStem(objectName)}.glb`);
});
downloadRecipeButton.addEventListener('click', () => {
  if (!lastResultRecipe) return;
  const source = lastResultRecipe;
  saveBlob(new Blob([source], { type: 'application/json;charset=utf-8' }), `${filenameStem(objectName)}-recipe.json`);
});

shareButton.addEventListener('click', async () => {
  if (customRecipe) return;
  const url = new URL(window.location.href);
  url.search = settingsQuery(settings);
  try {
    await navigator.clipboard.writeText(url.toString());
    shareNote.textContent = 'Link copied. It restores the current preset and controls.';
  } catch {
    shareNote.textContent = url.toString();
  }
  shareNote.classList.remove('visually-hidden');
  window.setTimeout(() => shareNote.classList.add('visually-hidden'), 6000);
});

window.addEventListener('pagehide', (event) => {
  if (event.persisted) {
    stopObsoleteRun('Generation cancelled while the page was cached; last valid mesh kept.');
    variations.stop();
  } else {
    variations.stop();
    generator.dispose();
    variationGenerator.dispose();
    thumbnailer?.dispose();
    thumbnailer = null;
  }
  viewer?.dispose();
  viewer = null;
});

window.addEventListener('pageshow', (event) => {
  if (event.persisted) initializeViewer();
});

void generate(recipeText, { ...settings }, false);
