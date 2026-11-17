import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { wasmRustPackages } from '../scripts/wasm-notices.ts';

const webRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repositoryRoot = resolve(webRoot, '..');
const dist = join(webRoot, 'dist');

test('production dist carries current app, npm, and wasm dependency notices', () => {
  const rustNotices = readFileSync(join(dist, 'THIRD-PARTY-NOTICES.txt'), 'utf8');
  const npmNotices = readFileSync(join(dist, 'THIRD-PARTY-NOTICES-npm.md'), 'utf8');
  const rustPackages = wasmRustPackages();

  for (const pkg of rustPackages) {
    const heading = `Rust dependency: ${pkg.name} v${pkg.version}`;
    assert.ok(rustNotices.includes(heading), `missing ${heading}`);
    const root = dirname(pkg.manifest_path);
    for (const file of readdirSync(root, { withFileTypes: true })) {
      if (file.isFile() && file.name.startsWith('LICENSE')) {
        const expected = readFileSync(join(root, file.name), 'utf8');
        assert.ok(rustNotices.includes(`${heading}\nFile: ${file.name}\n\n${expected}`), `missing ${pkg.name}/${file.name}`);
      }
    }
  }

  for (const license of ['LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.ok(rustNotices.includes(readFileSync(join(repositoryRoot, license), 'utf8')), `includes SimForge ${license} verbatim`);
  }
  const threePackage = JSON.parse(readFileSync(join(webRoot, 'node_modules', 'three', 'package.json'), 'utf8'));
  const threeLicense = readFileSync(join(webRoot, 'node_modules', 'three', 'LICENSE'), 'utf8');
  assert.ok(npmNotices.includes(`## three - ${threePackage.version}`), 'names the bundled Three.js version');
  assert.ok(npmNotices.includes(threeLicense.trim()), 'Vite bundles Three.js license text');
  assert.equal(
    readFileSync(join(dist, 'fonts', 'OFL-Inter.txt'), 'utf8'),
    readFileSync(join(webRoot, 'public', 'fonts', 'OFL-Inter.txt'), 'utf8'),
    'bundles Inter OFL verbatim',
  );
});
