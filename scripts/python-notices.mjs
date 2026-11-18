import { existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { cargoDependencyPackages, packageNotices } from './rust-notices.ts';

const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const manifestPath = join(repositoryRoot, 'crates', 'simforge_py', 'Cargo.toml');
const noticesPath = join(repositoryRoot, 'crates', 'simforge_py', 'python', 'simforge', 'THIRD-PARTY-NOTICES.txt');

function pythonRustPackages() {
  return cargoDependencyPackages(manifestPath, repositoryRoot, 'all', 'Python', ['pyo3/extension-module']);
}

function generateNotices(packages) {
  return packages.flatMap(packageNotices).join('\n').replace(/\n$/, '');
}

function main(args) {
  if (args.length > 1 || (args.length === 1 && args[0] !== '--check')) {
    throw new Error('Usage: node --experimental-strip-types scripts/python-notices.mjs [--check]');
  }
  const packages = pythonRustPackages();
  const generated = generateNotices(packages);
  if (args[0] === '--check') {
    const current = existsSync(noticesPath) ? readFileSync(noticesPath, 'utf8') : null;
    if (current !== generated) throw new Error('Python THIRD-PARTY-NOTICES.txt is missing or stale; run node --experimental-strip-types scripts/python-notices.mjs');
    process.stdout.write(`Python dependency notices are current (${packages.length} packages).\n`);
    return;
  }
  const temporaryPath = `${noticesPath}.${process.pid}.tmp`;
  writeFileSync(temporaryPath, generated);
  renameSync(temporaryPath, noticesPath);
  process.stdout.write(`Wrote ${noticesPath}\n`);
}

main(process.argv.slice(2));
