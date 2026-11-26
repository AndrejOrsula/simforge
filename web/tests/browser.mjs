import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { access, constants, readFile, mkdir, stat, writeFile } from 'node:fs/promises';
import { inflateSync } from 'node:zlib';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

const here = path.dirname(fileURLToPath(import.meta.url));
const webRoot = path.resolve(here, '..');
const distRoot = path.join(webRoot, 'dist');
const basePath = '/nested/simforge/';
const timeoutMs = 45_000;

function args(argv) {
  const values = { output: path.resolve(webRoot, '../target/web/browser-results') };
  for (let index = 0; index < argv.length; index += 1) {
    const key = argv[index];
    if (!['--output', '--native-report', '--native-glb'].includes(key)) {
      throw new Error(`Unknown argument: ${key}`);
    }
    const value = argv[index + 1];
    if (!value || value.startsWith('--')) throw new Error(`${key} requires a path`);
    values[key.slice(2).replace(/-([a-z])/g, (_match, letter) => letter.toUpperCase())] = path.resolve(value);
    index += 1;
  }
  return values;
}

async function firstReadable(paths) {
  for (const candidate of paths) {
    try {
      await access(candidate, constants.X_OK);
      return candidate;
    } catch {
      // Try the next explicitly supported local browser.
    }
  }
  throw new Error(`No headless Chrome found. Set CHROME_BIN or install one of: ${paths.join(', ')}`);
}

async function browserExecutable() {
  const candidates = [
    process.env.CHROME_BIN,
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
    chromium.executablePath(),
  ].filter(Boolean);
  return firstReadable(candidates);
}

function contentType(file) {
  const extension = path.extname(file).toLowerCase();
  return ({
    '.css': 'text/css; charset=utf-8',
    '.html': 'text/html; charset=utf-8',
    '.js': 'text/javascript; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.svg': 'image/svg+xml',
    '.wasm': 'application/wasm',
    '.woff2': 'font/woff2',
  })[extension] ?? 'application/octet-stream';
}

async function serveBuiltSite() {
  await stat(path.join(distRoot, 'index.html'));
  const requests = [];
  const server = createServer(async (request, response) => {
    const url = new URL(request.url ?? '/', 'http://127.0.0.1');
    if (url.pathname === '/favicon.ico') {
      response.writeHead(204).end();
      return;
    }
    const isEmbedHost = url.pathname === `${basePath}embed-host.html`;
    const requestedPath = decodeURIComponent(url.pathname.slice(basePath.length));
    if (!url.pathname.startsWith(basePath)) {
      response.writeHead(404).end('Not found');
      return;
    }
    const embedHtml = `<!doctype html><html lang="en" data-theme="light"><head><meta charset="utf-8"><title>Embed host</title></head><body><iframe title="SimForge demo" src="${basePath}#dark" width="1000" height="800"></iframe></body></html>`;
    if (isEmbedHost) {
      response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(embedHtml);
      return;
    }
    const normalized = path.normalize(requestedPath || 'index.html');
    if (normalized.startsWith('..') || path.isAbsolute(normalized)) {
      response.writeHead(403).end('Forbidden');
      return;
    }
    const file = path.join(distRoot, normalized);
    try {
      const body = await readFile(file);
      requests.push({ path: url.pathname, status: 200, type: contentType(file) });
      response.writeHead(200, {
        'content-type': contentType(file),
        'cache-control': 'no-store',
      }).end(body);
    } catch {
      requests.push({ path: url.pathname, status: 404, type: contentType(file) });
      response.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' }).end('Built asset not found');
    }
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  const address = server.address();
  assert.ok(address && typeof address === 'object');
  return { server, requests, origin: `http://127.0.0.1:${address.port}` };
}

function attachDiagnostics(page, diagnostics, label, expectedOrigin) {
  page.on('console', (message) => {
    if (message.type() === 'warning') {
      diagnostics.consoleWarnings.push({ page: label, text: message.text() });
      return;
    }
    if (message.type() !== 'error') return;
    const text = message.text();
    const matchesInjectedAsset = diagnostics.injectedAssets?.some(({ path: injectedPath }) =>
      text.includes(injectedPath) && /\b404\b/.test(text),
    );
    if (matchesInjectedAsset) {
      diagnostics.expectedConsoleErrors.push({ page: label, text });
    } else {
      diagnostics.consoleErrors.push({ page: label, text });
    }
  });
  page.on('pageerror', (error) => diagnostics.pageErrors.push({ page: label, text: error.message }));
  page.on('requestfailed', (request) => {
    const requestUrl = new URL(request.url());
    const expected = diagnostics.injectedAssets?.find(({ path: injectedPath }) => injectedPath === requestUrl.pathname);
    const failure = { page: label, url: request.url(), failure: request.failure()?.errorText ?? 'unknown' };
    if (expected && expected.count < 1) {
      expected.count += 1;
      diagnostics.expectedRequestFailures.push({ ...failure, kind: expected.kind });
    } else {
      diagnostics.requestFailures.push(failure);
    }
  });
  page.on('response', (response) => {
    if (response.status() < 400) return;
    diagnostics.badResponses.push({ page: label, status: response.status(), url: response.url() });
  });
  page.on('request', (request) => {
    const requestUrl = new URL(request.url());
    if (!['data:', 'blob:'].includes(requestUrl.protocol) && requestUrl.origin !== expectedOrigin) {
      diagnostics.externalRequests.push({ page: label, url: request.url() });
    } else if (requestUrl.origin === expectedOrigin) {
      diagnostics.localRequests.push({ page: label, path: requestUrl.pathname, resourceType: request.resourceType() });
    }
  });
}

async function waitForReady(page) {
  await page.locator('#generation-status').waitFor({ state: 'visible', timeout: timeoutMs });
  await page.waitForFunction(() => {
    const status = document.querySelector('#generation-status')?.textContent ?? '';
    const download = document.querySelector('#download-glb');
    return /ready|generated|complete/i.test(status) && download instanceof HTMLButtonElement && !download.disabled;
  }, undefined, { timeout: timeoutMs });
  assert.equal(await page.locator('#cancel-button').isVisible(), false, 'cancel control is hidden after generation completes');
  await waitForFirstVariation(page);
}

// The first thumbnail confirms the background worker has loaded its modules.
// Cancelling or navigating earlier can abort that download in Chromium.
async function waitForFirstVariation(page) {
  await page.locator('#variations[hidden], #variation-list button.variation:enabled').first()
    .waitFor({ state: 'attached', timeout: timeoutMs });
}

// Tags the thumbnails now on the page, so that a later wait can tell a redraw from leftovers.
async function markVariations(page) {
  await page.locator('#variation-list button.variation').evaluateAll((buttons) => buttons.forEach((button) => { button.dataset.stale = ''; }));
}

// Six drawn thumbnails, none tagged by markVariations, for the seeds after the last result's.
async function waitForAllVariations(page, message) {
  await page.waitForFunction(() => {
    const buttons = [...document.querySelectorAll('#variation-list button.variation')];
    return buttons.length === 6 && buttons.every((button) => !button.disabled && !('stale' in button.dataset) &&
      button.querySelector('img')?.src.startsWith('data:image/png'));
  }, undefined, { timeout: timeoutMs }).catch(() => assert.fail(message));
  const seed = BigInt((await currentReport(page)).seed);
  const seeds = await page.locator('#variation-list button.variation').evaluateAll((buttons) => buttons.map((button) => button.dataset.seed));
  assert.deepEqual(seeds, [1, 2, 3, 4, 5, 6].map((step) => BigInt.asUintN(64, seed + BigInt(step)).toString()), message);
}

// The preview as displayed, once pending frames are drawn.
async function canvasPng(page) {
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  return page.locator('#asset-canvas').screenshot();
}

async function generateCurrent(page) {
  await page.locator('#generate-button').click();
  await waitForReady(page);
}

async function applyRecipe(page, recipe) {
  await page.locator('#recipe-editor').fill(recipe);
  await page.locator('#apply-recipe').click();
}

async function saveDownload(page, selector, getPath) {
  const downloadReady = page.waitForEvent('download');
  await page.locator(selector).click();
  const download = await downloadReady;
  const outputPath = getPath(download);
  await download.saveAs(outputPath);
  return outputPath;
}

async function currentReport(page) {
  return page.evaluate(() => window.__browserAcceptanceReport ?? null);
}

async function waitForFailure(page, phrase) {
  await page.waitForFunction((pattern) => {
    const texts = [
      document.querySelector('#generation-status')?.textContent,
      document.querySelector('#recipe-error')?.textContent,
      document.querySelector('#preview-message')?.textContent,
    ].filter(Boolean).join(' ');
    return new RegExp(pattern, 'i').test(texts);
  }, phrase.source, { timeout: timeoutMs });
}

async function readSettings(page) {
  return page.evaluate(() => ({
    preset: document.querySelector('[data-preset][aria-pressed="true"]')?.getAttribute('data-preset'),
    seed: document.querySelector('#seed-input')?.value,
    detail: Number(document.querySelector('#detail-input')?.value),
    amplitude: Number(document.querySelector('#amplitude-input')?.value),
    frequency: Number(document.querySelector('#frequency-input')?.value),
    scale: Number(document.querySelector('#scale-input')?.value),
    color: document.querySelector('#color-input')?.value.toLowerCase(),
    roughness: Number(document.querySelector('#roughness-input')?.value),
  }));
}

function parseGlb(buffer) {
  assert.ok(buffer.byteLength >= 20, 'downloaded GLB has a header and JSON chunk');
  const view = new DataView(buffer.buffer, buffer.byteOffset, buffer.byteLength);
  assert.equal(view.getUint32(0, true), 0x46546c67, 'GLB magic is glTF');
  assert.equal(view.getUint32(4, true), 2, 'GLB version is 2');
  assert.equal(view.getUint32(8, true), buffer.byteLength, 'GLB declared length matches file length');
  assert.equal(view.getUint32(16, true), 0x4e4f534a, 'first GLB chunk is JSON');
  const jsonLength = view.getUint32(12, true);
  assert.ok(jsonLength > 1 && 20 + jsonLength <= buffer.byteLength, 'GLB JSON chunk is bounded by file');
  const json = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer.buffer, buffer.byteOffset + 20, jsonLength)).trim());
  const binaryOffset = 20 + jsonLength;
  assert.ok(binaryOffset + 8 <= buffer.byteLength, 'GLB contains a binary chunk');
  const binaryLength = view.getUint32(binaryOffset, true);
  assert.equal(view.getUint32(binaryOffset + 4, true), 0x004e4942, 'second GLB chunk is BIN');
  assert.equal(binaryOffset + 8 + binaryLength, buffer.byteLength, 'GLB binary chunk reaches the declared end');
  assert.equal(json.asset?.version, '2.0');
  assert.ok(Array.isArray(json.buffers) && json.buffers[0]?.byteLength > 0 && json.buffers[0].byteLength <= binaryLength);
  assert.ok(Array.isArray(json.bufferViews) && json.bufferViews.length > 0);
  assert.ok(Array.isArray(json.meshes) && json.meshes.length > 0, 'GLB contains meshes');
  assert.ok(Array.isArray(json.nodes) && json.nodes.length > 0, 'GLB contains scene nodes');
  assert.ok(Array.isArray(json.materials) && json.materials.length > 0, 'GLB contains material data');
  for (const mesh of json.meshes) {
    assert.ok(Array.isArray(mesh.primitives) && mesh.primitives.length > 0);
    for (const primitive of mesh.primitives) {
      assert.ok(Number.isInteger(primitive.attributes?.POSITION));
      const accessor = json.accessors?.[primitive.attributes.POSITION];
      assert.ok(accessor && accessor.type === 'VEC3' && accessor.count > 0);
      assert.ok(accessor.min?.every(Number.isFinite) && accessor.max?.every(Number.isFinite));
      assert.ok(accessor.min.every((value, index) => value <= accessor.max[index]));
    }
  }
  return { json, meshCount: json.meshes.length, nodeCount: json.nodes.length };
}

function closeEnough(left, right, label, tolerance = 1e-6) {
  assert.ok(Number.isFinite(left) && Number.isFinite(right), `${label} are finite`);
  assert.ok(Math.abs(left - right) <= tolerance * Math.max(1, Math.abs(left), Math.abs(right)), `${label}: ${left} != ${right}`);
}

async function compareNative(reportPath, nativeGlbPath, browserReport, browserGlbPath) {
  const native = JSON.parse(await readFile(reportPath, 'utf8'));
  assert.equal(native.schema_version, browserReport.schema_version);
  assert.equal(native.recipe_hash, browserReport.recipe_hash, 'native and browser recipe hashes match');
  assert.equal(native.seed, browserReport.seed);
  for (const key of ['objects', 'vertices', 'triangles']) {
    assert.equal(native.stats[key], browserReport.stats[key], `${key} matches native`);
  }
  if (native.stats.bounds === null || browserReport.stats.bounds === null) {
    assert.equal(browserReport.stats.bounds, native.stats.bounds);
  } else {
    for (const key of ['min', 'max']) {
      assert.equal(native.stats.bounds[key].length, browserReport.stats.bounds[key].length);
      for (let index = 0; index < native.stats.bounds[key].length; index += 1) {
        closeEnough(native.stats.bounds[key][index], browserReport.stats.bounds[key][index], `bounds.${key}[${index}]`);
      }
    }
  }
  assert.equal(native.quality.length, browserReport.quality.length);
  for (let index = 0; index < native.quality.length; index += 1) {
    const expected = native.quality[index];
    const actual = browserReport.quality[index];
    assert.equal(expected.object_name, actual.object_name);
    for (const key of ['vertices', 'triangles', 'unique_edges', 'boundary_edges', 'nonmanifold_edges', 'inconsistent_winding_edges', 'connected_components', 'isolated_vertices', 'degenerate_triangles']) {
      assert.equal(expected.metrics[key], actual.metrics[key], `${key} matches native`);
    }
    for (const key of ['surface_area', 'signed_volume']) {
      if (expected.metrics[key] === null || actual.metrics[key] === null) assert.equal(actual.metrics[key], expected.metrics[key]);
      else closeEnough(expected.metrics[key], actual.metrics[key], key);
    }
  }
  if (nativeGlbPath) {
    const [nativeGlb, browserGlb] = await Promise.all([readFile(nativeGlbPath), readFile(browserGlbPath)]);
    const [nativeModel, browserModel] = [parseGlb(nativeGlb), parseGlb(browserGlb)];
    assert.equal(nativeModel.meshCount, browserModel.meshCount, 'native and browser GLB mesh counts match');
    assert.equal(nativeModel.nodeCount, browserModel.nodeCount, 'native and browser GLB node counts match');
    assert.equal(nativeModel.json.materials.length, browserModel.json.materials.length, 'native and browser GLB material counts match');
  }
  return { recipeHash: native.recipe_hash, stats: native.stats, glbCompared: Boolean(nativeGlbPath) };
}

async function screenshotCanvas(page, outputPath) {
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  const canvas = page.locator('#asset-canvas');
  const pagePng = await page.screenshot({ path: outputPath, fullPage: true });
  assert.equal(pagePng.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
  const canvasPng = await canvas.screenshot();
  const pixels = inspectPng(canvasPng);
  assert.ok(pixels.colors >= 16, `canvas contains varied rendered pixels (${pixels.colors} colors)`);
  assert.ok(pixels.nonBackgroundRatio > 0.01, `canvas has visible geometry pixels (${pixels.nonBackgroundRatio})`);
  return { pageBytes: pagePng.byteLength, canvas: { bytes: canvasPng.byteLength, ...pixels } };
}

function inspectPng(png) {
  const chunks = [];
  let width;
  let height;
  let bitDepth;
  let colorType;
  for (let offset = 8; offset < png.length;) {
    const size = png.readUInt32BE(offset);
    const type = png.toString('ascii', offset + 4, offset + 8);
    const data = png.subarray(offset + 8, offset + 8 + size);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
    } else if (type === 'IDAT') chunks.push(data);
    offset += size + 12;
    if (type === 'IEND') break;
  }
  assert.ok(width && height && bitDepth === 8 && (colorType === 2 || colorType === 6), 'canvas screenshot uses 8-bit RGB/RGBA PNG');
  const channels = colorType === 6 ? 4 : 3;
  const stride = width * channels;
  const data = inflateSync(Buffer.concat(chunks));
  assert.equal(data.length, height * (stride + 1));
  const decoded = Buffer.alloc(height * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c;
    const pa = Math.abs(p - a);
    const pb = Math.abs(p - b);
    const pc = Math.abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
  };
  for (let y = 0; y < height; y += 1) {
    const sourceOffset = y * (stride + 1);
    const targetOffset = y * stride;
    const filter = data[sourceOffset];
    for (let x = 0; x < stride; x += 1) {
      const raw = data[sourceOffset + x + 1];
      const left = x >= channels ? decoded[targetOffset + x - channels] : 0;
      const up = y > 0 ? decoded[targetOffset + x - stride] : 0;
      const upperLeft = y > 0 && x >= channels ? decoded[targetOffset + x - stride - channels] : 0;
      const predictor = filter === 0 ? 0 : filter === 1 ? left : filter === 2 ? up :
        filter === 3 ? Math.floor((left + up) / 2) : filter === 4 ? paeth(left, up, upperLeft) : NaN;
      assert.ok(Number.isFinite(predictor), `PNG filter ${filter} is supported`);
      decoded[targetOffset + x] = (raw + predictor) & 0xff;
    }
  }
  const colors = new Set();
  const counts = new Map();
  for (let y = 0; y < height; y += 2) {
    for (let x = 0; x < width; x += 2) {
      const offset = y * stride + x * channels;
      const key = `${decoded[offset]},${decoded[offset + 1]},${decoded[offset + 2]}`;
      colors.add(key);
      counts.set(key, (counts.get(key) ?? 0) + 1);
    }
  }
  const background = [...counts.entries()].sort((left, right) => right[1] - left[1])[0]?.[0];
  const samples = [...counts.values()].reduce((sum, count) => sum + count, 0);
  const backgroundSamples = background ? counts.get(background) : 0;
  return { width, height, colors: colors.size, nonBackgroundRatio: samples ? 1 - backgroundSamples / samples : 0 };
}

async function main() {
  const options = args(process.argv.slice(2));
  if (options.nativeGlb && !options.nativeReport) throw new Error('--native-glb requires --native-report');
  await mkdir(options.output, { recursive: true });
  const { server, requests, origin } = await serveBuiltSite();
  const diagnostics = { consoleErrors: [], expectedConsoleErrors: [], consoleWarnings: [], pageErrors: [], requestFailures: [], expectedRequestFailures: [], badResponses: [], externalRequests: [], localRequests: [], injectedAssets: [] };
  const results = {
    baseUrl: `${origin}${basePath}`,
    browser: {},
    renderer: null,
    viewports: [{ width: 1440, height: 1000, deviceScaleFactor: 1 }, { width: 390, height: 844, deviceScaleFactor: 1 }],
    checks: [],
    requests,
    diagnostics,
    artifacts: {},
    nativeParity: null,
  };
  let browser;
  let page;
  try {
    const executablePath = await browserExecutable();
    browser = await chromium.launch({
      executablePath,
      headless: true,
      args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--disable-gpu-sandbox', '--no-sandbox'],
    });
    results.browser = { executablePath, version: browser.version(), headless: true, rendererMode: 'software WebGL required' };
    const context = await browser.newContext({
      viewport: { width: 1440, height: 1000 },
      deviceScaleFactor: 1,
      reducedMotion: 'reduce',
      acceptDownloads: true,
      permissions: ['clipboard-read', 'clipboard-write'],
    });
    const injected = { worker: 0, wasm: 0, assets: [] };
    diagnostics.injectedAssets = injected.assets;
    await context.route('**/*', async (route) => {
      const requestUrl = new URL(route.request().url());
      const pathname = requestUrl.pathname;
      const workerAsset = /\/assets\/worker-[^/]+\.js$/.test(pathname);
      const wasmAsset = pathname.endsWith('.wasm');
      if (workerAsset && injected.worker === 0) {
        injected.worker += 1;
        injected.assets.push({ kind: 'worker', path: pathname, status: 404, count: 0 });
        await route.fulfill({ status: 404, contentType: 'text/plain', body: 'Injected missing worker asset' });
        return;
      }
      if (wasmAsset && injected.wasm === 0) {
        injected.wasm += 1;
        injected.assets.push({ kind: 'wasm', path: pathname, status: 404, count: 0 });
        await route.fulfill({ status: 404, contentType: 'text/plain', body: 'Injected missing WASM asset' });
        return;
      }
      await route.continue();
    });

    page = await context.newPage();
    attachDiagnostics(page, diagnostics, 'desktop', origin);
    await page.addInitScript(() => {
      // The seed-variation worker generates other seeds; only the preview worker's events are recorded.
      const variationWorkers = new WeakSet();
      const NativeWorker = window.Worker;
      window.Worker = class extends NativeWorker {
        constructor(url, options) {
          super(url, options);
          if (options?.name === 'simforge-variations') variationWorkers.add(this);
        }
      };
      const descriptor = Object.getOwnPropertyDescriptor(NativeWorker.prototype, 'onmessage');
      if (!descriptor?.set) return;
      Object.defineProperty(NativeWorker.prototype, 'onmessage', {
        configurable: descriptor.configurable,
        enumerable: descriptor.enumerable,
        get: descriptor.get,
        set(handler) {
          descriptor.set.call(this, typeof handler === 'function' && !variationWorkers.has(this) ? (event) => {
            if (event.data?.type === 'result') {
              window.__browserAcceptanceReport = event.data.report;
              window.__browserAcceptanceWorkerEvent = { type: 'result', id: event.data.id, report: event.data.report };
            } else if (event.data?.type === 'error') {
              window.__browserAcceptanceWorkerEvent = {
                type: 'error', id: event.data.id, message: event.data.message,
              };
            }
            handler.call(this, event);
          } : handler);
        },
      });
    });
    await page.goto(`${origin}${basePath}#dark`, { waitUntil: 'networkidle' });
    await page.locator('#recipe-editor').waitFor({ state: 'attached' });
    await page.keyboard.press('Tab');
    await page.waitForFunction(() => {
      const element = document.querySelector('.skip-link');
      return document.activeElement === element && element instanceof HTMLElement && getComputedStyle(element).opacity === '1';
    }, undefined, { timeout: timeoutMs });
    const focusedSkipLink = await page.locator('.skip-link').evaluate((element) => {
      const rect = element.getBoundingClientRect();
      return {
        focused: document.activeElement === element,
        opacity: getComputedStyle(element).opacity,
        bounds: { top: rect.top, right: rect.right, bottom: rect.bottom, left: rect.left, width: rect.width, height: rect.height },
        viewport: { width: innerWidth, height: innerHeight },
      };
    });
    assert.equal(focusedSkipLink.focused, true, 'the first Tab on a fresh document focuses the skip link');
    assert.equal(focusedSkipLink.opacity, '1', 'focused skip link is fully visible');
    assert.ok(
      focusedSkipLink.bounds.width > 0 && focusedSkipLink.bounds.height > 0 &&
      focusedSkipLink.bounds.left >= 0 && focusedSkipLink.bounds.top >= 0 &&
      focusedSkipLink.bounds.right <= focusedSkipLink.viewport.width &&
      focusedSkipLink.bounds.bottom <= focusedSkipLink.viewport.height,
      `focused skip link is inside the viewport: ${JSON.stringify(focusedSkipLink)}`,
    );
    results.skipLinkKeyboard = focusedSkipLink;
    await page.locator('#generate-button').focus();
    await page.waitForFunction(() => {
      const element = document.querySelector('.skip-link');
      return element instanceof HTMLElement && getComputedStyle(element).opacity === '0';
    }, undefined, { timeout: timeoutMs });
    const blurredSkipLinkOpacity = await page.locator('.skip-link').evaluate((element) => getComputedStyle(element).opacity);
    assert.equal(blurredSkipLinkOpacity, '0', 'skip link fades after focus moves to an ordinary control');
    results.skipLinkKeyboard.blurredOpacity = blurredSkipLinkOpacity;
    await waitForFailure(page, /worker|wasm|failed|could not|load/i);
    results.checks.push('injected worker/WASM load failure is visible');
    await page.locator('#generate-button').click();
    await waitForFailure(page, /worker|wasm|failed|could not|load/i);
    await page.locator('#generate-button').click();
    await waitForReady(page);
    assert.equal(injected.worker, 1, 'first worker request was deliberately failed');
    assert.equal(injected.wasm, 1, 'first WASM request was deliberately failed');
    results.checks.push('worker and WASM retry succeeds');

    assert.equal(await page.locator('#live-toggle').getAttribute('aria-pressed'), 'true', 'live updates start on');
    const liveBaseline = (await currentReport(page))?.recipe_hash;
    const liveAmplitude = await page.locator('#amplitude-input').inputValue();
    const setAmplitude = (value) => page.locator('#amplitude-input').evaluate((input, next) => {
      input.value = next;
      input.dispatchEvent(new Event('input', { bubbles: true }));
    }, value);
    const waitForLiveHash = async (accept) => {
      await page.waitForFunction(accept, liveBaseline, { timeout: timeoutMs });
      await waitForReady(page);
    };
    await setAmplitude(String(Number(liveAmplitude) + 0.05));
    assert.match(await page.locator('#generation-status').textContent(), /updating/i, 'a settings change in live mode announces the update');
    await waitForLiveHash((previous) => Boolean(window.__browserAcceptanceReport?.recipe_hash) && window.__browserAcceptanceReport.recipe_hash !== previous);
    assert.match(await page.locator('#generation-status').textContent(), /^Generated .+ · (<1 ms|\d+ ms|\d+\.\d s)$/, 'live result reports its generation time');
    await setAmplitude(liveAmplitude);
    await waitForLiveHash((previous) => window.__browserAcceptanceReport?.recipe_hash === previous);
    await page.locator('#live-toggle').click();
    assert.equal(await page.locator('#live-toggle').getAttribute('aria-pressed'), 'false', 'live toggle turns live updates off');
    assert.equal(await page.evaluate(() => localStorage.getItem('simforge-live')), '0', 'live preference is stored');
    results.checks.push('live mode regenerates after a settings change, reports timing, and turns off persistently');

    const variationSeed = await page.locator('#seed-input').inputValue();
    await waitForAllVariations(page, 'a result draws six variations');
    const variationSeeds = await page.locator('#variation-list button.variation').evaluateAll((buttons) => buttons.map((button) => button.dataset.seed));
    assert.deepEqual(variationSeeds, [1, 2, 3, 4, 5, 6].map((step) => (BigInt(variationSeed) + BigInt(step)).toString()), 'variations show the next six seeds');
    const pickedSeed = variationSeeds[2];
    await page.locator(`#variation-list button.variation[data-seed="${pickedSeed}"]`).click();
    await page.waitForFunction((seed) => window.__browserAcceptanceReport?.seed === seed, pickedSeed, { timeout: timeoutMs });
    await waitForReady(page);
    assert.equal(await page.locator('#seed-input').inputValue(), pickedSeed, 'choosing a variation adopts its seed');
    await page.locator('#seed-input').fill(variationSeed);
    await generateCurrent(page);
    assert.equal((await currentReport(page))?.seed, variationSeed);
    results.checks.push('seed variations render the next six seeds and adopt a chosen one');

    const initialGeneration = await currentReport(page);
    assert.ok(initialGeneration?.stats.vertices > 0 && initialGeneration?.stats.triangles > 0, 'default WASM generation contains geometry');
    const renderer = await page.evaluate(() => {
      const canvas = document.querySelector('#asset-canvas');
      const gl = canvas?.getContext('webgl2') ?? canvas?.getContext('webgl');
      const extension = gl?.getExtension('WEBGL_debug_renderer_info');
      return {
        contextAvailable: Boolean(gl),
        vendor: extension ? gl.getParameter(extension.UNMASKED_VENDOR_WEBGL) : gl?.getParameter(gl.VENDOR),
        renderer: extension ? gl.getParameter(extension.UNMASKED_RENDERER_WEBGL) : gl?.getParameter(gl.RENDERER),
        canvas: { width: canvas?.width, height: canvas?.height },
      };
    });
    assert.equal(renderer.contextAvailable, true, 'WebGL context is available');
    assert.match(renderer.renderer, /SwiftShader|llvmpipe|lavapipe/i, 'WebGL uses a software renderer');
    results.renderer = renderer;
    const contentSecurityPolicy = await page.evaluate(() =>
      document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.getAttribute('content') ?? null,
    );
    assert.ok(contentSecurityPolicy, 'built page delivers a Content-Security-Policy meta element');
    for (const directive of ["default-src 'self'", "script-src 'self' 'wasm-unsafe-eval'", "object-src 'none'", "base-uri 'self'"]) {
      assert.ok(contentSecurityPolicy.split(';').map((part) => part.trim()).includes(directive), `CSP contains ${directive}`);
    }
    results.contentSecurityPolicy = contentSecurityPolicy;
    results.checks.push('Content-Security-Policy is delivered and generation runs under it');
    results.checks.push('default generation reports visible mesh and geometry statistics');
    const recipeGraph = await page.evaluate(() => ({
      nodes: [...document.querySelectorAll('#graph-view .graph-node')].map((node) => ({
        className: node.getAttribute('class'),
        operation: node.querySelector('title')?.textContent?.split(': ')[1].split(' (')[0] ?? '',
        label: node.querySelector('.graph-node-op')?.textContent ?? '',
      })),
      label: document.querySelector('#graph-view')?.getAttribute('aria-label') ?? '',
    }));
    assert.deepEqual(recipeGraph.nodes, [
      { className: 'graph-node graph-op-uvsphere', operation: 'UvSphere', label: 'Sphere' },
      { className: 'graph-node graph-op-noisedisplace is-output', operation: 'NoiseDisplace', label: 'Surface noise' },
    ], 'graph labels stay readable while retaining each recipe operation ID');
    assert.ok(recipeGraph.label.includes(`${recipeGraph.nodes[0].label} (${recipeGraph.nodes[0].operation})`));
    assert.ok(recipeGraph.label.includes(`${recipeGraph.nodes[1].label} (${recipeGraph.nodes[1].operation}) (final step)`));
    results.checks.push('graph uses readable labels and preserves operation IDs in its text alternative');

    await page.locator('#inspector > summary').click();
    await page.locator('#summary-counts').waitFor({ state: 'visible' });
    const { stats } = await currentReport(page);
    const counts = new Intl.NumberFormat(await page.evaluate(() => navigator.language));
    const totals = (await page.locator('#summary-counts').innerText()).split(' · ');
    assert.deepEqual(totals, [
      `${counts.format(stats.objects)} object${stats.objects === 1 ? '' : 's'}`,
      `${counts.format(stats.vertices)} vertices`,
      `${counts.format(stats.triangles)} triangles`,
    ]);
    const inspectorFields = await page.locator('#stats-grid .stat-cell > span').allTextContents();
    assert.deepEqual(inspectorFields, ['Bounds (m)', 'Recipe hash', 'Seed']);
    assert.match(await page.locator('#stats-grid .stat-cell strong').first().innerText(), /^X .+\nY .+\nZ .+$/);
    results.screenshots = {};
    results.screenshots.desktopDark = await screenshotCanvas(page, path.join(options.output, 'desktop-dark.png'));
    results.artifacts.desktopDark = 'desktop-dark.png';

    const presetButtons = page.locator('[data-preset]');
    const presetIds = ['rock', 'asteroid', 'boulders', 'rover', 'terrain', 'assembly', 'primitives'];
    assert.equal(await presetButtons.count(), presetIds.length, 'all seven preset choices are exposed');
    await page.locator('#generate-button').focus();
    await page.mouse.move(0, 0);
    const selectedPreset = page.locator('#preset-list [data-preset][aria-pressed="true"]');
    assert.equal(await selectedPreset.count(), 1, 'one preset is selected');
    const otherPreset = page.locator('#preset-list [data-preset][aria-pressed="false"]').first();
    const visibleText = (button, selector) => button.locator(selector).evaluate((text) => {
      const { width, height } = text.getBoundingClientRect();
      return width > 1 && height > 1;
    });
    const checkAccessiblePresetName = async (button) => {
      const [title, description] = await button.evaluate((element) => [
        element.querySelector('strong')?.textContent?.trim() ?? '',
        element.querySelector('span')?.textContent?.trim() ?? '',
      ]);
      const escape = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      const fullName = new RegExp(`${escape(title)}[\\s\\S]*${escape(description)}`);
      assert.equal(await page.getByRole('button', { name: fullName }).count(), 1, 'preset accessible name includes its description');
    };
    assert.equal(await visibleText(selectedPreset, 'span'), true, 'selected preset description is visible');
    assert.equal(await visibleText(otherPreset, 'strong'), true, 'unselected preset name stays visible');
    assert.equal(await visibleText(otherPreset, 'span'), false, 'unselected preset description is visually hidden at rest');
    await checkAccessiblePresetName(selectedPreset);
    await checkAccessiblePresetName(otherPreset);
    await otherPreset.hover();
    assert.equal(await visibleText(otherPreset, 'span'), true, 'hovered preset description is visible');
    await page.mouse.move(0, 0);
    await presetButtons.first().focus();
    await page.keyboard.press('Tab');
    const keyboardPreset = page.locator('#preset-list [data-preset]:focus-visible');
    assert.equal(await keyboardPreset.count(), 1, 'keyboard focus reaches a preset choice');
    assert.equal(await keyboardPreset.getAttribute('aria-pressed'), 'false', 'keyboard focus reaches an unselected preset');
    assert.equal(await visibleText(keyboardPreset, 'span'), true, 'keyboard-focused preset description is visible');
    results.checks.push('preset captions show for selection, hover and keyboard focus; all descriptions stay in accessible names');
    for (const preset of presetIds) {
      await page.locator(`[data-preset="${preset}"]`).click();
      await generateCurrent(page);
      assert.equal((await page.locator('#recipe-editor').inputValue()).includes(`simforge_${preset}`), true, `${preset} recipe is selected`);
      results.checks.push(`${preset} preset generates`);
    }

    await page.locator('[data-preset="rock"]').click();
    await page.locator('#seed-input').fill('12345');
    await generateCurrent(page);
    const firstRock = await currentReport(page);
    const firstRun = await page.evaluate(() => window.__browserAcceptanceWorkerEvent.id);
    await generateCurrent(page);
    assert.notEqual(await page.evaluate(() => window.__browserAcceptanceWorkerEvent.id), firstRun, 'the replay is a new run');
    const replayRock = await currentReport(page);
    assert.deepEqual(replayRock.scene, firstRock.scene, 'same-seed mesh replay is stable');
    await page.locator('#seed-input').fill('12346');
    await generateCurrent(page);
    const changedRock = await currentReport(page);
    assert.notDeepEqual(changedRock.scene, replayRock.scene, 'changing seed changes generated rock geometry');
    results.checks.push('seed change alters rock; replay at identical seed is stable');

    await page.locator('#seed-input').fill('not-a-seed');
    await page.locator('#generate-button').click();
    await page.locator('#seed-help').waitFor({ state: 'visible' });
    assert.equal(await page.locator('#seed-input').getAttribute('aria-invalid'), 'true');
    const priorInvalidSeedReport = await currentReport(page);
    await page.locator('#apply-recipe').click();
    await page.locator('#seed-help').waitFor({ state: 'visible' });
    assert.deepEqual(await currentReport(page), priorInvalidSeedReport, 'invalid seed blocks Apply recipe and preserves the last result');
    assert.match(await page.locator('#generation-status').innerText(), /invalid seed/i, 'Apply recipe reports the invalid seed');
    assert.equal(await page.locator('#cancel-button').isVisible(), false, 'invalid seed does not start generation');
    await page.locator('#seed-input').fill('12346');
    await generateCurrent(page);
    results.checks.push('invalid seed blocks both generation actions and valid seed recovers');

    const validRecipe = await page.locator('#recipe-editor').inputValue();
    await applyRecipe(page, '{ invalid json');
    // Editing alone already sets a status naming the recipe, so require Apply's own parse failure.
    await page.waitForFunction(() => {
      const error = document.querySelector('#recipe-error');
      const status = document.querySelector('#generation-status')?.textContent ?? '';
      return error instanceof HTMLElement && !error.hidden && /json|unexpected|expected/i.test(error.textContent ?? '') &&
        /could not be applied/i.test(status);
    }, undefined, { timeout: timeoutMs });
    await applyRecipe(page, validRecipe);
    await waitForReady(page);
    results.checks.push('invalid recipe edit reports error and recovers');

    const validValue = JSON.parse(validRecipe);
    const graphObject = validValue.objects.find((object) => object.geometry?.kind === 'graph');
    assert.ok(graphObject, 'selected recipe has graph geometry');
    const graph = graphObject.geometry.graph;
    const outputNode = graph.nodes[graph.output];
    graph.nodes[graph.output] = { ...outputNode, op: 'UnknownOperation' };
    await markVariations(page);
    await applyRecipe(page, JSON.stringify(validValue));
    await waitForFailure(page, /unknown|operation|graph|invalid/i);
    await waitForAllVariations(page, 'a failed run redraws the variations it interrupted');
    const capRecipe = JSON.parse(validRecipe);
    const capGraph = capRecipe.objects.find((object) => object.geometry?.kind === 'graph').geometry.graph;
    for (let index = 0; index < 129; index += 1) capGraph.nodes[`cap_${index}`] = { op: 'Cube', size: [1, 1, 1] };
    await applyRecipe(page, JSON.stringify(capRecipe));
    await waitForFailure(page, /limit|node|128|graph/i);
    await waitForFirstVariation(page);
    await applyRecipe(page, validRecipe);
    await waitForReady(page);
    assert.equal(await page.locator('#share-button').isDisabled(), true, 'custom recipe disables share links');
    await page.locator('[data-preset="terrain"]').click();
    assert.equal(await page.locator('#share-button').isDisabled(), false, 'preset selection exits custom recipe mode');
    assert.match(await page.locator('#recipe-editor').inputValue(), /simforge_terrain/);
    await generateCurrent(page);
    results.checks.push('native unknown operation and graph cap errors are surfaced; valid recipe recovers');

    await page.goto(`${origin}${basePath}?preset=rock&seed=987654321#dark`, { waitUntil: 'networkidle' });
    await waitForReady(page);
    const successfulRecipe = JSON.parse(await page.locator('#recipe-editor').inputValue());
    const glbPath = await saveDownload(page, '#download-glb', (download) =>
      path.join(options.output, download.suggestedFilename() || 'simforge.glb'));
    const glbInfo = parseGlb(await readFile(glbPath));
    const recipePath = await saveDownload(page, '#download-recipe', (download) =>
      path.join(options.output, download.suggestedFilename() || 'simforge-recipe.json'));
    const downloadedRecipe = JSON.parse(await readFile(recipePath, 'utf8'));
    assert.deepEqual(downloadedRecipe, successfulRecipe, 'downloaded recipe matches the recipe used by the successful generation');
    results.artifacts.glb = path.basename(glbPath);
    results.artifacts.recipe = path.basename(recipePath);
    results.glb = { bytes: (await stat(glbPath)).size, meshes: glbInfo.meshCount, nodes: glbInfo.nodeCount };
    results.checks.push('downloaded native GLB header, JSON, mesh accessors, bounds, and material validate');

    const previousGlbBytes = await readFile(glbPath);
    await page.locator('#amplitude-input').evaluate((input) => {
      const control = input;
      const step = Number(control.step) || 0.01;
      const next = Math.min(Number(control.max), Number(control.value) + step);
      control.value = String(next === Number(control.value) ? Number(control.value) - step : next);
      control.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const draftGlbPath = await saveDownload(page, '#download-glb', () =>
      path.join(options.output, 'draft-last-result.glb'));
    assert.deepEqual(await readFile(draftGlbPath), previousGlbBytes, 'settings draft keeps the successful GLB downloadable unchanged');
    const draftRecipePath = await saveDownload(page, '#download-recipe', () =>
      path.join(options.output, 'draft-recipe.json'));
    assert.deepEqual(JSON.parse(await readFile(draftRecipePath, 'utf8')), successfulRecipe, 'recipe download stays paired with the successful GLB after settings draft edit');
    results.checks.push('settings draft preserves paired successful GLB and recipe downloads');

    const lastSuccessfulReport = await currentReport(page);
    assert.ok(lastSuccessfulReport?.recipe_hash, 'last successful recipe hash is available before settings edits');
    const lastSuccessfulTitle = await page.locator('#asset-title').innerText();
    await page.locator('[data-preset="terrain"]').click();
    assert.equal(
      await page.locator('#asset-title').innerText(),
      lastSuccessfulTitle,
      'changing presets keeps the preview title paired with the last successful result',
    );
    const settingsBeforeShare = await readSettings(page);
    await page.locator('#share-button').click();
    const shareText = await page.evaluate(() => navigator.clipboard.readText());
    assert.equal(await page.locator('.download-row #share-note').innerText(), 'Preset link copied.', 'the copy is confirmed beside the Share button');
    const shared = new URL(shareText);
    assert.equal(shared.origin, origin);
    const params = shared.searchParams;
    assert.equal(params.get('preset'), settingsBeforeShare.preset);
    assert.equal(params.get('seed'), settingsBeforeShare.seed);
    assert.equal(Number(params.get('detail')), settingsBeforeShare.detail);
    assert.equal(Number(params.get('amplitude')), settingsBeforeShare.amplitude);
    assert.equal(Number(params.get('frequency')), settingsBeforeShare.frequency);
    assert.equal(Number(params.get('scale')), settingsBeforeShare.scale);
    assert.equal(params.get('color'), settingsBeforeShare.color);
    assert.equal(Number(params.get('roughness')), settingsBeforeShare.roughness);
    // Reload so startup reads the new share URL and generates its recipe.
    await page.goto('about:blank');
    await page.goto(shareText, { waitUntil: 'networkidle' });
    await waitForReady(page);
    assert.deepEqual(await readSettings(page), settingsBeforeShare, 'shared settings load back exactly');
    const sharedReport = await currentReport(page);
    assert.ok(sharedReport?.recipe_hash, 'shared settings produce a current worker report');
    assert.notEqual(
      sharedReport.recipe_hash,
      lastSuccessfulReport.recipe_hash,
      'shared settings generate a recipe distinct from the last result before the settings edits',
    );
    results.checks.push('share link round-trips every setting');

    await page.goto(`${origin}${basePath}#dark`, { waitUntil: 'networkidle' });
    await waitForReady(page);
    assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
    await page.locator('.top-links [data-demo-theme-toggle]').click();
    await page.waitForFunction(() => document.documentElement.dataset.theme === 'light');
    results.screenshots.desktopLight = await screenshotCanvas(page, path.join(options.output, 'desktop-light.png'));
    results.artifacts.desktopLight = 'desktop-light.png';
    const gridToken = () => page.locator('#asset-canvas').evaluate((canvas) => getComputedStyle(canvas).getPropertyValue('--lab-canvas-grid').trim());
    results.gridTokens = { light: await gridToken() };
    await page.locator('.top-links [data-demo-theme-toggle]').click();
    await page.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
    results.gridTokens.dark = await gridToken();
    assert.ok(results.gridTokens.light && results.gridTokens.dark, `grid colour tokens resolve in both themes: ${JSON.stringify(results.gridTokens)}`);
    results.checks.push('light/dark toggle and fragment selection work');

    const host = page;
    await host.goto(`${origin}${basePath}embed-host.html`, { waitUntil: 'networkidle' });
    const frame = host.frameLocator('iframe[title="SimForge demo"]');
    await frame.locator('#recipe-editor').waitFor({ state: 'attached' });
    await frame.locator('#generation-status').waitFor({ state: 'visible' });
    const child = host.frames().find((item) => item !== host.mainFrame());
    assert.ok(child);
    await waitForReady(child);
    assert.equal(await child.locator('html').getAttribute('data-embedded'), '');
    assert.equal(await child.locator('html').getAttribute('data-theme'), 'light', 'parent theme overrides child fragment');
    await host.locator('html').evaluate((element) => element.setAttribute('data-theme', 'dark'));
    await child.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
    assert.equal(await frame.locator('.demo-home').evaluate((element) => getComputedStyle(element).display), 'none');
    assert.equal(await frame.locator('.demo-theme-toggle').first().evaluate((element) => getComputedStyle(element).display), 'none');
    results.checks.push('same-origin embed follows parent theme and hides host navigation/theme controls');
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(`${origin}${basePath}#light`, { waitUntil: 'networkidle' });
    await waitForReady(page);
    assert.equal(await page.locator('#live-toggle').getAttribute('aria-pressed'), 'false', 'live preference survives a reload');
    const mobileGeometry = await page.evaluate(() => ({
      viewport: document.documentElement.clientWidth,
      document: document.documentElement.scrollWidth,
      body: document.body.scrollWidth,
      canvas: document.querySelector('#asset-canvas').getBoundingClientRect().toJSON(),
    }));
    assert.ok(mobileGeometry.document <= mobileGeometry.viewport, `390px has no horizontal document overflow: ${JSON.stringify(mobileGeometry)}`);
    assert.ok(mobileGeometry.body <= mobileGeometry.viewport, `390px body has no horizontal overflow`);
    const mobileActions = await page.evaluate(() => {
      const bounds = (selector) => {
        const rect = document.querySelector(selector).getBoundingClientRect();
        return { top: rect.top, bottom: rect.bottom };
      };
      return {
        download: bounds('#download-glb'),
        generate: bounds('#generate-button'),
        variations: bounds('#variations'),
        settings: bounds('.controls-card'),
        viewportHeight: window.innerHeight,
        downloadEnabled: !document.querySelector('#download-glb').disabled,
      };
    });
    assert.equal(mobileActions.downloadEnabled, true, 'the generated GLB is available to download');
    assert.ok(
      mobileActions.download.top >= mobileActions.generate.bottom
        && mobileActions.download.bottom <= mobileActions.variations.top
        && mobileActions.download.bottom <= mobileActions.settings.top,
      `download follows generation controls before optional sections: ${JSON.stringify(mobileActions)}`,
    );
    assert.ok(
      mobileActions.download.top >= 0 && mobileActions.download.bottom <= mobileActions.viewportHeight,
      `download is visible in the initial mobile viewport: ${JSON.stringify(mobileActions)}`,
    );
    results.mobileActions = mobileActions;
    results.checks.push('390px download is enabled beside the preview, before optional sections, and initially visible');
    results.screenshots.mobile = await screenshotCanvas(page, path.join(options.output, 'mobile.png'));
    results.artifacts.mobile = 'mobile.png';
    await page.locator('#inspector > summary').click();
    const axisLineCounts = await page.locator('#stats-grid .stat-cell strong').first().evaluate((cell) => {
      const text = cell.firstChild;
      const range = document.createRange();
      let start = 0;
      return text.textContent.split('\n').map((axis) => {
        range.setStart(text, start);
        range.setEnd(text, start + axis.length);
        start += axis.length + 1;
        return range.getClientRects().length;
      });
    });
    assert.deepEqual(axisLineCounts, [1, 1, 1], 'each bounds axis fits on one line at 390px');
    await page.locator('#inspector > summary').click();
    await page.setViewportSize({ width: 320, height: 844 });
    const narrowWidth = await page.evaluate(() => ({ viewport: document.documentElement.clientWidth, scroll: document.documentElement.scrollWidth }));
    assert.ok(narrowWidth.scroll <= narrowWidth.viewport, `320px has no horizontal document overflow`);
    await page.locator('#wireframe-toggle').focus();
    const beforeWireframe = await page.locator('#wireframe-toggle').getAttribute('aria-pressed');
    await page.keyboard.press('Space');
    assert.notEqual(await page.locator('#wireframe-toggle').getAttribute('aria-pressed'), beforeWireframe, 'keyboard activates native wireframe button');
    const beforeGrid = await page.locator('#grid-toggle').getAttribute('aria-pressed');
    await page.locator('#grid-toggle').focus();
    await page.keyboard.press('Space');
    assert.notEqual(await page.locator('#grid-toggle').getAttribute('aria-pressed'), beforeGrid, 'keyboard activates ground grid button');
    assert.equal(await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches), true);
    assert.ok(await page.locator('#generate-button').evaluate((button) =>
      getComputedStyle(button).transitionDuration.split(',').every((value) => Number.parseFloat(value) <= 0.00001),
    ), 'reduced motion shortens control transitions');
    assert.equal(await page.locator('#spin-toggle').getAttribute('aria-pressed'), 'false', 'reduced motion starts without turntable spin');
    await page.locator('#spin-toggle').click();
    assert.equal(await page.locator('#spin-toggle').getAttribute('aria-pressed'), 'true', 'spin toggle starts the turntable');
    const spinBox = await page.locator('#asset-canvas').boundingBox();
    await page.mouse.move(spinBox.x + spinBox.width / 2, spinBox.y + spinBox.height / 2);
    await page.mouse.down();
    await page.mouse.move(spinBox.x + spinBox.width / 2 + 30, spinBox.y + spinBox.height / 2);
    await page.mouse.up();
    await page.waitForFunction(() => document.querySelector('#spin-toggle')?.getAttribute('aria-pressed') === 'false', undefined, { timeout: timeoutMs });
    results.checks.push('turntable spin is off under reduced motion, toggles on, and stops when the user orbits');
    await page.locator('#fit-button').focus();
    await page.keyboard.press('Enter');
    await page.locator('#asset-canvas').focus();
    const beforeOrbit = await canvasPng(page);
    await page.keyboard.press('ArrowLeft');
    assert.equal(beforeOrbit.equals(await canvasPng(page)), false, 'an arrow key orbits the preview');
    await page.keyboard.press('Home');
    assert.equal(await page.evaluate(() => document.activeElement?.id), 'asset-canvas', 'canvas receives keyboard navigation');
    await page.locator('#grid-toggle').click();
    results.checks.push('390px and 320px fit without horizontal overflow; native controls, canvas keys, and reduced motion work');

    // The model worker is intentionally synchronous; double submit is the real UI path for supersession.
    await page.evaluate(() => {
      document.querySelector('#generate-button').click();
      const seed = document.querySelector('#seed-input');
      seed.value = '18446744073709551614';
      seed.dispatchEvent(new Event('change', { bubbles: true }));
      document.querySelector('#generate-button').click();
    });
    await waitForReady(page);
    assert.equal(await page.locator('#seed-input').inputValue(), '18446744073709551614', 'latest rapid request seed is retained');
    assert.equal((await currentReport(page))?.seed, '18446744073709551614', 'latest rapid request produced the last worker result');
    assert.match(await page.locator('#stats-grid').textContent() ?? '', /18446744073709551614/, 'latest rapid request result is the displayed report');
    // Start and cancel a run as the first new thumbnail appears: its worker has loaded and five thumbnails are still to come.
    await page.evaluate((timeout) => new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('no new thumbnail appeared')), timeout);
      new MutationObserver((_, observer) => {
        observer.disconnect();
        clearTimeout(timer);
        for (const button of document.querySelectorAll('#variation-list button.variation')) button.dataset.stale = '';
        document.querySelector('#generate-button').click();
        document.querySelector('#cancel-button').click();
        resolve();
      }).observe(document.querySelector('#variation-list'), { subtree: true, attributeFilter: ['disabled'] });
      document.querySelector('#generate-button').click();
    }), timeoutMs);
    await waitForFailure(page, /cancelled/i);
    await waitForAllVariations(page, 'a cancelled run redraws the variations it interrupted');
    // Caching the page drops a Live update that is still waiting for its debounce.
    await page.locator('#live-toggle').click();
    await page.evaluate(() => {
      const seed = document.querySelector('#seed-input');
      seed.value = '987654320';
      seed.dispatchEvent(new Event('change', { bubbles: true }));
      window.dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true }));
      window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));
    });
    await page.waitForFunction(() => window.__browserAcceptanceReport?.seed === '987654320', undefined, { timeout: timeoutMs })
      .catch(() => assert.fail('a restored page resumes the Live update its caching dropped'));
    await page.locator('#live-toggle').click();
    await waitForReady(page);
    await page.locator('#seed-input').fill('987654321');
    await generateCurrent(page);
    results.checks.push('rapid replacement, cancellation, and subsequent generation preserve the latest result and its variations');

    await markVariations(page);
    await page.evaluate(() => {
      window.dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true }));
      window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));
    });
    await waitForAllVariations(page, 'a restored page redraws the variations its caching interrupted');
    await generateCurrent(page);
    const lifecycleReport = await currentReport(page);
    assert.ok(lifecycleReport?.stats.vertices > 0 && lifecycleReport.stats.triangles > 0, 'generation works after persisted page lifecycle events');
    results.screenshots.lifecycleRestored = await screenshotCanvas(page, path.join(options.output, 'lifecycle-restored.png'));
    results.artifacts.lifecycleRestored = 'lifecycle-restored.png';
    results.lifecycle = { mode: 'synthetic persisted PageTransitionEvent dispatch', limitation: 'does not prove browser back-forward cache eligibility or restoration' };
    results.checks.push('synthetic persisted pagehide/pageshow events preserve generation, variations and canvas rendering');

    const reports = await page.evaluate(() => ({
      summary: document.querySelector('#summary-counts')?.textContent,
      status: document.querySelector('#generation-status')?.textContent,
    }));
    const reportBytes = await page.locator('#recipe-editor').inputValue();
    const reportOutputPath = path.join(options.output, 'browser-recipe.json');
    await writeFile(reportOutputPath, `${reportBytes}\n`);
    results.report = { summary: reports.summary, status: reports.status, recipe: path.basename(reportOutputPath) };

    // Compare this recipe and its downloaded GLB with the native result.
    const finalGlbPath = await saveDownload(page, '#download-glb', () => path.join(options.output, 'parity-browser.glb'));
    const finalReportPath = options.nativeReport;
    const finalNativeGlb = options.nativeGlb;
    const browserReport = await currentReport(page);
    if (!browserReport) throw new Error('Worker did not produce a current generation report');
    const fullReportPath = path.join(options.output, 'browser-report.json');
    await writeFile(fullReportPath, `${JSON.stringify(browserReport, null, 2)}\n`);
    results.artifacts.browserReport = path.basename(fullReportPath);
    results.reportData = {
      recipeHash: browserReport.recipe_hash,
      seed: browserReport.seed,
      stats: browserReport.stats,
      quality: browserReport.quality.map(({ object_name, metrics }) => ({ object_name, metrics })),
    };
    if (finalReportPath) {
      results.nativeParity = await compareNative(finalReportPath, finalNativeGlb, browserReport, finalGlbPath);
    }

    const beforeLoss = await canvasPng(page);
    const lossResult = await page.evaluate(async () => {
      const canvas = document.querySelector('#asset-canvas');
      const gl = canvas?.getContext('webgl2');
      const extension = gl?.getExtension('WEBGL_lose_context');
      if (!canvas || !extension) return { supported: false };
      const lost = new Promise((resolve) => canvas.addEventListener('simforge-viewer-error', () => resolve('error'), { once: true }));
      const restored = new Promise((resolve) => canvas.addEventListener('simforge-viewer-restored', () => resolve('restored'), { once: true }));
      extension.loseContext();
      const error = await Promise.race([lost, new Promise((resolve) => setTimeout(() => resolve('timeout'), 3000))]);
      if (error !== 'error') return { supported: true, error };
      const overlayVisible = !document.querySelector('#preview-message').hidden;
      // WEBGL_lose_context rejects restoration before the loss event finishes.
      // A promise resolved inside its listener can resume before that boundary.
      await new Promise((resolve) => setTimeout(resolve, 0));
      extension.restoreContext();
      const restoration = await Promise.race([restored, new Promise((resolve) => setTimeout(() => resolve('timeout'), 5000))]);
      return { supported: true, error, overlayVisible, restoration, overlayHidden: document.querySelector('#preview-message').hidden };
    });
    assert.equal(lossResult.supported, true, 'software WebGL exposes WEBGL_lose_context');
    assert.equal(lossResult.error, 'error', 'context loss reaches the viewer error handler');
    assert.equal(lossResult.overlayVisible, true, 'context loss displays the preview recovery overlay');
    assert.equal(lossResult.restoration, 'restored', 'context restoration reaches the viewer handler');
    assert.equal(lossResult.overlayHidden, true, 'restored context clears the preview overlay');
    assert.equal(beforeLoss.equals(await canvasPng(page)), true, 'a restored context draws the preview as before, lighting included');
    results.checks.push('controlled WebGL context loss and restoration clears the preview overlay');

    // Exercise the renderer's user-facing failure without changing the real browser context.
    const unsupported = page;
    await unsupported.addInitScript(() => {
      const original = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (type, ...rest) {
        if (type === 'webgl' || type === 'webgl2' || type === 'experimental-webgl') return null;
        return original.call(this, type, ...rest);
      };
    });
    await unsupported.goto(`${origin}${basePath}#dark`, { waitUntil: 'networkidle' });
    await waitForReady(unsupported);
    await unsupported.locator('#preview-message').waitFor({ state: 'visible', timeout: timeoutMs });
    assert.match(await unsupported.locator('#preview-message').innerText(), /webgl|graphics|browser|support/i);
    await unsupported.locator('#preview-message button', { hasText: 'Retry preview' }).waitFor({ state: 'visible' });
    results.checks.push('unsupported WebGL shows a helpful message and still enables the GLB download');

    await page.close();
    await context.close();
    const injectedPaths = new Set(injected.assets.map(({ path: assetPath }) => assetPath));
    const unexpectedHttpErrors = diagnostics.badResponses.filter(({ status, url }) =>
      status !== 404 || !injectedPaths.has(new URL(url).pathname),
    );
    assert.equal(diagnostics.externalRequests.length, 0, `no external runtime requests: ${JSON.stringify(diagnostics.externalRequests)}`);
    const outOfBaseRequests = diagnostics.localRequests.filter(({ path: requestPath }) =>
      !requestPath.startsWith(basePath) && requestPath !== '/favicon.ico',
    );
    assert.deepEqual(outOfBaseRequests, [], `all demo requests stay under the nested base: ${JSON.stringify(outOfBaseRequests)}`);
    const successfulAssets = requests.filter(({ status }) => status === 200);
    assert.ok(successfulAssets.some(({ path: requestPath }) => /\/assets\/worker-[^/]+\.js$/.test(requestPath)), 'module worker loaded from nested base');
    assert.ok(successfulAssets.some(({ path: requestPath, type }) => requestPath.endsWith('.wasm') && type === 'application/wasm'), 'WASM binary loaded from nested base');
    const fontAssets = successfulAssets.filter(({ path: requestPath }) => requestPath.endsWith('.woff2'));
    assert.ok(fontAssets.length > 0 && fontAssets.every(({ path: requestPath }) => requestPath.startsWith(basePath)), 'font loaded successfully from nested base');
    assert.equal(diagnostics.pageErrors.length, 0, `no uncaught browser errors: ${JSON.stringify(diagnostics.pageErrors)}`);
    assert.equal(diagnostics.consoleErrors.length, 0, `no console errors: ${JSON.stringify(diagnostics.consoleErrors)}`);
    const colorWarnings = diagnostics.consoleWarnings.filter(({ text }) => /\bColor: /.test(text));
    assert.deepEqual(colorWarnings, [], 'theme colours parse without three.js Color warnings');
    assert.equal(diagnostics.requestFailures.length, 0, `no failed network requests: ${JSON.stringify(diagnostics.requestFailures)}`);
    assert.deepEqual(unexpectedHttpErrors, [], 'no unexpected non-success responses');
    results.injectedFailures = injected;
    results.nestedAssets = { worker: true, wasm: true, fonts: fontAssets.map(({ path: requestPath }) => requestPath) };
    results.checks.push('no external runtime requests, uncaught errors, console errors, three.js Color warnings, or unexpected HTTP failures');
    await writeFile(path.join(options.output, 'report.json'), `${JSON.stringify(results, null, 2)}\n`);
    process.stdout.write(`Passed ${results.checks.length} browser checks. Results in ${options.output}\n`);
  } catch (error) {
    results.failure = error.stack ?? String(error);
    if (page && !page.isClosed()) {
      try {
        results.failurePage = await page.evaluate(() => {
          const describe = (selector) => {
            const element = document.querySelector(selector);
            if (!element) return { present: false };
            const style = getComputedStyle(element);
            return {
              present: true,
              visible: !element.hidden && style.display !== 'none' && style.visibility !== 'hidden',
              text: element.textContent?.trim() ?? '',
            };
          };
          return {
            url: location.href,
            generationStatus: {
              ...describe('#generation-status'),
              state: document.querySelector('#generation-status')?.getAttribute('data-state') ?? null,
            },
            recipeError: describe('#recipe-error'),
            previewMessage: describe('#preview-message'),
            latestWorkerEvent: window.__browserAcceptanceWorkerEvent ?? null,
            downloadGlbDisabled: document.querySelector('#download-glb')?.disabled ?? null,
          };
        });
        const failureScreenshot = path.join(options.output, 'failure.png');
        try {
          await page.screenshot({ path: failureScreenshot, fullPage: true, timeout: 5000 });
          results.failureScreenshot = path.basename(failureScreenshot);
        } catch (screenshotError) {
          results.failureScreenshotError = screenshotError.stack ?? String(screenshotError);
        }
      } catch (diagnosticError) {
        results.failureDiagnosticsError = diagnosticError.stack ?? String(diagnosticError);
      }
    }
    try {
      await writeFile(path.join(options.output, 'report.json'), `${JSON.stringify(results, null, 2)}\n`);
    } catch (writeError) {
      process.stderr.write(`Could not write browser failure report: ${writeError.stack ?? writeError}\n`);
    }
    throw error;
  } finally {
    await browser?.close();
    await new Promise((resolve) => server.close(resolve));
  }
}

main().catch((error) => {
  process.stderr.write(`${error.stack ?? error}\n`);
  process.exitCode = 1;
});
