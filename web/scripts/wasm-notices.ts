import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';

interface CargoPackage {
  name: string;
  version: string;
  source: string | null;
  manifest_path: string;
  license_file: string | null;
}

const webRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repositoryRoot = resolve(webRoot, '..');
const manifestPath = join(repositoryRoot, 'crates', 'simforge_web', 'Cargo.toml');
const target = 'wasm32-unknown-unknown';

function cargo(args: string[]): string {
  return execFileSync('cargo', args, { cwd: repositoryRoot, encoding: 'utf8' });
}

function packageLicenseFiles(pkg: CargoPackage): string[] {
  const packageRoot = dirname(pkg.manifest_path);
  const files = new Set<string>();
  if (pkg.license_file) files.add(resolve(packageRoot, pkg.license_file));
  for (const entry of readdirSync(packageRoot, { withFileTypes: true })) {
    if (entry.isFile() && /^(license|licence|copying|copyright|notice|unlicense|patents)/i.test(entry.name)) {
      files.add(join(packageRoot, entry.name));
    }
  }
  if (files.size === 0) throw new Error(`No license or notice text found for Rust dependency ${pkg.name} ${pkg.version}`);
  return [...files].sort();
}

function selectWasmRustPackages(tree: string, metadataPackages: CargoPackage[]): CargoPackage[] {
  const packages = new Map(metadataPackages.map((pkg) => [`${pkg.name} v${pkg.version}`, pkg]));
  // Cargo prints name and version before any path or repeated-dependency annotation.
  const dependencyIds = tree.trim().split('\n').map((line) => line.trim().split(/\s+/, 2).join(' '));
  return [...new Set(dependencyIds)].sort().map((id) => {
    const pkg = packages.get(id);
    if (!pkg) throw new Error(`Cargo metadata did not resolve wasm32 dependency ${id}`);
    return pkg;
  }).filter((pkg) => pkg.source !== null);
}

function wasmRustPackages(): CargoPackage[] {
  const tree = cargo([
    'tree', '--manifest-path', manifestPath, '--locked', '--target', target,
    '-e', 'normal,build', '--prefix', 'none', '--format', '{p}',
  ]);
  const metadata = JSON.parse(cargo([
    'metadata', '--manifest-path', manifestPath, '--locked', '--format-version', '1', '--filter-platform', target,
  ])) as { packages: CargoPackage[] };
  return selectWasmRustPackages(tree, metadata.packages);
}

function packageNotices(pkg: CargoPackage): string[] {
  return packageLicenseFiles(pkg).map((file) =>
    `Rust dependency: ${pkg.name} v${pkg.version}\nFile: ${basename(file)}\n\n${readFileSync(file, 'utf8')}\n`);
}

function rustDependencyNotices(): string[] {
  return wasmRustPackages().flatMap(packageNotices);
}

function wasmNoticesPlugin(): Plugin {
  return {
    name: 'simforge-wasm-notices',
    generateBundle() {
      const simforge = [
        `SimForge\nFile: LICENSE-MIT\n\n${readFileSync(join(repositoryRoot, 'LICENSE-MIT'), 'utf8')}\n`,
        `SimForge\nFile: LICENSE-APACHE\n\n${readFileSync(join(repositoryRoot, 'LICENSE-APACHE'), 'utf8')}\n`,
      ];
      this.emitFile({
        type: 'asset',
        fileName: 'THIRD-PARTY-NOTICES.txt',
        source: [...simforge, ...rustDependencyNotices()].join('\n'),
      });
    },
  };
}

export { packageNotices, selectWasmRustPackages, wasmNoticesPlugin, wasmRustPackages };
