import assert from 'node:assert/strict';
import { mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { packageNotices, selectWasmRustPackages } from '../scripts/wasm-notices.ts';

interface CargoPackage {
  name: string;
  version: string;
  source: string | null;
  manifest_path: string;
  license_file: string | null;
}

const packageRecord = (name: string, version: string, source: string | null = 'registry+https://example.invalid'): CargoPackage => ({
  name,
  version,
  source,
  manifest_path: '',
  license_file: null,
});

test('Cargo tree selection is complete, sorted, deduplicated, and target-only', () => {
  const packages = [
    packageRecord('simforge_web', '0.1.0', null),
    packageRecord('beta', '4.5.6'),
    packageRecord('alpha', '1.2.3'),
    packageRecord('host-only', '7.8.9'),
  ];
  assert.deepEqual(
    selectWasmRustPackages('simforge_web v0.1.0\nbeta v4.5.6\nalpha v1.2.3\nbeta v4.5.6 (*)\n', packages)
      .map(({ name, version }) => [name, version]),
    [['alpha', '1.2.3'], ['beta', '4.5.6']],
  );
  assert.throws(() => selectWasmRustPackages('missing v9.8.7\n', packages),
    /Cargo metadata did not resolve wasm32 dependency missing v9\.8\.7/);
});

test('package notices include license_file and supplemental notice files', async (t) => {
  const root = await mkdtemp(join(tmpdir(), 'simforge-wasm-notices-'));
  t.after(async () => rm(root, { recursive: true, force: true }));
  const packageRoot = join(root, 'package');
  await mkdir(packageRoot);
  await writeFile(join(packageRoot, 'TERMS.txt'), 'Primary license terms\n');
  await writeFile(join(packageRoot, 'NOTICE-extra'), 'Supplemental terms\n');
  await writeFile(join(packageRoot, 'README.md'), 'Not a license or notice\n');
  const pkg = { ...packageRecord('alpha', '1.2.3'), manifest_path: join(packageRoot, 'Cargo.toml'), license_file: 'TERMS.txt' };

  const notices = packageNotices(pkg);
  const license = await readFile(join(packageRoot, 'TERMS.txt'), 'utf8');
  const supplemental = await readFile(join(packageRoot, 'NOTICE-extra'), 'utf8');
  assert.equal(notices.length, 2);
  assert.ok(notices.every((notice) => notice.includes('Rust dependency: alpha v1.2.3')));
  assert.ok(notices.some((notice) => notice.includes(license)));
  assert.ok(notices.some((notice) => notice.includes(supplemental)));
});

test('package without license or notice text is rejected', async (t) => {
  const root = await mkdtemp(join(tmpdir(), 'simforge-wasm-notices-'));
  t.after(async () => rm(root, { recursive: true, force: true }));
  const packageRoot = join(root, 'package');
  await mkdir(packageRoot);
  const pkg = { ...packageRecord('unlicensed', '1.0.0'), manifest_path: join(packageRoot, 'Cargo.toml') };

  assert.throws(() => packageNotices(pkg), /No license or notice text found for Rust dependency unlicensed 1\.0\.0/);
});

test('r-efi AUTHORS is accepted only when it contains all declared license terms', async (t) => {
  const root = await mkdtemp(join(tmpdir(), 'simforge-r-efi-notices-'));
  t.after(async () => rm(root, { recursive: true, force: true }));
  const packageRoot = join(root, 'package');
  await mkdir(packageRoot);
  const pkg = { ...packageRecord('r-efi', '6.0.0'), manifest_path: join(packageRoot, 'Cargo.toml') };
  const authors = [
    'Permission is hereby granted, free of charge, to any person',
    'Licensed under the Apache License, Version 2.0',
    'GNU Lesser General Public License',
    'Copyright (C) 2026 Example',
  ].join('\n');

  await writeFile(join(packageRoot, 'AUTHORS'), authors);
  assert.deepEqual(packageNotices(pkg).map((notice) => notice.split('\n', 2)[1]), ['File: AUTHORS']);
  assert.ok(packageNotices(pkg)[0].includes(authors));

  await writeFile(join(packageRoot, 'AUTHORS'), 'Alice Example <alice@example.invalid>\n');
  assert.throws(() => packageNotices(pkg), /r-efi AUTHORS does not contain all declared license terms/);
});
