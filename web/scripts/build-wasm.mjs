import { spawnSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const webRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repositoryRoot = resolve(webRoot, '..');
const bindgenVersion = 'wasm-bindgen 0.2.130';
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

// Inherited compiler flags would change the release WASM bytes, and CARGO_ENCODED_RUSTFLAGS would
// replace the path remaps below, so only warning denial passes through.
function inheritedRustFlags() {
  if (process.env.CARGO_ENCODED_RUSTFLAGS !== undefined) {
    throw new Error('CARGO_ENCODED_RUSTFLAGS would override the reproducible WASM flags; unset it');
  }
  const tokens = process.env.RUSTFLAGS?.trim().split(/\s+/).filter(Boolean) ?? [];
  const allowed = [];
  for (let index = 0; index < tokens.length; index += 1) {
    const token = tokens[index];
    if (token === '-Dwarnings' || token === '--deny=warnings') {
      allowed.push(token);
    } else if ((token === '-D' || token === '--deny') && tokens[index + 1] === 'warnings') {
      allowed.push(token, tokens[index + 1]);
      index += 1;
    } else {
      throw new Error(
        `RUSTFLAGS entry ${JSON.stringify(token)} is not allowed for the reproducible WASM build; only -D warnings passes through`,
      );
    }
  }
  return allowed;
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
const existingRustFlags = inheritedRustFlags();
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
// rustc applies the last matching remap, so longer (more specific) prefixes go last:
// the repository and toolchain directories usually sit under the home directory.
const remaps = [
  [repositoryRoot, '.'],
  [userHome, '/home/build'],
  [cargoHome, '/cargo'],
  [rustupHome, '/rustup'],
  [rustSysroot, '/rust/toolchain'],
]
  .sort(([left], [right]) => left.length - right.length)
  .map(([from, to]) => `--remap-path-prefix=${from}=${to}`);
const rustFlags = [...existingRustFlags, ...remaps].join(' ');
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
