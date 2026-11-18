import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';
import { cargoDependencyPackages, packageNotices, selectRustPackages } from '../../scripts/rust-notices.ts';
import type { CargoPackage } from '../../scripts/rust-notices.ts';

const webRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repositoryRoot = resolve(webRoot, '..');
const manifestPath = join(repositoryRoot, 'crates', 'simforge_web', 'Cargo.toml');
const target = 'wasm32-unknown-unknown';

function selectWasmRustPackages(tree: string, metadataPackages: CargoPackage[]): CargoPackage[] {
  return selectRustPackages(tree, metadataPackages, 'wasm32');
}

function wasmRustPackages() {
  return cargoDependencyPackages(manifestPath, repositoryRoot, target, 'wasm32');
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
