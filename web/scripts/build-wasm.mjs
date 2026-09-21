import { spawnSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const webRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repositoryRoot = resolve(webRoot, '..');
const bindgenVersion = 'wasm-bindgen 0.2.126';
const targetDirectory = process.env.CARGO_TARGET_DIR
  ? resolve(process.env.CARGO_TARGET_DIR)
  : join(repositoryRoot, 'target', 'web', 'cargo');
const wasmPath = join(targetDirectory, 'wasm32-unknown-unknown', 'release', 'simforge_web.wasm');
const outputDirectory = join(webRoot, 'public', 'wasm');

function run(program, args, options = {}) {
  const result = spawnSync(program, args, {
    cwd: repositoryRoot,
    env: process.env,
    stdio: 'inherit',
    ...options,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${program} ${args.join(' ')} failed with status ${result.status ?? 'unknown'}`);
  }
  return result;
}

function bindgenCliVersion() {
  const result = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8' });
  if (result.error) throw new Error(`wasm-bindgen CLI is required (${bindgenVersion})`, { cause: result.error });
  const actual = result.stdout.trim();
  if (result.status !== 0 || actual !== bindgenVersion) {
    throw new Error(`wasm-bindgen CLI version mismatch: expected ${bindgenVersion}, got ${actual || 'no version output'}`);
  }
}

bindgenCliVersion();
mkdirSync(outputDirectory, { recursive: true });

const cargoArgs = [
  'build',
  '--manifest-path',
  join(repositoryRoot, 'crates', 'simforge_web', 'Cargo.toml'),
  '--locked',
  '--target',
  'wasm32-unknown-unknown',
  '--release',
];
const existingRustFlags = process.env.RUSTFLAGS?.trim();
const userHome = resolve(process.env.HOME || homedir());
const cargoHome = resolve(process.env.CARGO_HOME || join(homedir(), '.cargo'));
const rustupHome = resolve(process.env.RUSTUP_HOME || join(homedir(), '.rustup'));
const sysrootResult = spawnSync('rustc', ['--print', 'sysroot'], { encoding: 'utf8' });
if (sysrootResult.error || sysrootResult.status !== 0) {
  throw new Error('could not determine Rust sysroot for reproducible path remapping', {
    cause: sysrootResult.error,
  });
}
const rustSysroot = resolve(sysrootResult.stdout.trim());
const remaps = [
  `--remap-path-prefix=${repositoryRoot}=.`,
  `--remap-path-prefix=${userHome}=/home/build`,
  `--remap-path-prefix=${cargoHome}=/cargo`,
  `--remap-path-prefix=${rustupHome}=/rustup`,
  `--remap-path-prefix=${rustSysroot}=/rust/toolchain`,
];
const rustFlags = [existingRustFlags, ...remaps]
  .filter(Boolean)
  .join(' ');
run('cargo', cargoArgs, {
  env: {
    ...process.env,
    CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS || '1',
    CARGO_TARGET_DIR: targetDirectory,
    RUSTFLAGS: rustFlags,
  },
});

run('wasm-bindgen', [
  '--target',
  'web',
  '--out-dir',
  outputDirectory,
  '--out-name',
  'simforge_web',
  wasmPath,
]);
