import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';

export interface CargoPackage {
  name: string;
  version: string;
  source: string | null;
  manifest_path: string;
  license_file: string | null;
}

function cargoDependencyPackages(
  manifestPath: string,
  workingDirectory: string,
  target: string,
  dependencyLabel: string,
  features: string[] = [],
): CargoPackage[] {
  const cargo = (args: string[]): string => execFileSync('cargo', args, { cwd: workingDirectory, encoding: 'utf8' });
  const featureArgs = features.flatMap((feature) => ['--features', feature]);
  const tree = cargo([
    'tree', '--manifest-path', manifestPath, '--locked', '--target', target,
    '-e', 'normal,build', ...featureArgs, '--prefix', 'none', '--format', '{p}',
  ]);
  const metadataArgs = ['metadata', '--manifest-path', manifestPath, '--locked', '--format-version', '1', ...featureArgs];
  if (target !== 'all') metadataArgs.push('--filter-platform', target);
  const metadata = JSON.parse(cargo(metadataArgs)) as { packages: CargoPackage[] };
  return selectRustPackages(tree, metadata.packages, dependencyLabel);
}

function selectRustPackages(tree: string, metadataPackages: CargoPackage[], dependencyLabel = 'Rust'): CargoPackage[] {
  const packages = new Map(metadataPackages.map((pkg) => [`${pkg.name} v${pkg.version}`, pkg]));
  // Cargo prints name and version before any path or repeated-dependency annotation.
  const dependencyIds = tree.trim().split('\n').map((line) => line.trim().split(/\s+/, 2).join(' '));
  return [...new Set(dependencyIds)].sort().map((id) => {
    const pkg = packages.get(id);
    if (!pkg) throw new Error(`Cargo metadata did not resolve ${dependencyLabel} dependency ${id}`);
    return pkg;
  }).filter((pkg) => pkg.source !== null);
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
  if (files.size === 0 && pkg.name === 'r-efi') {
    const authorsFile = join(packageRoot, 'AUTHORS');
    const authors = readFileSync(authorsFile, 'utf8');
    const licenseTerms = [
      'Permission is hereby granted, free of charge',
      'Licensed under the Apache License, Version 2.0',
      'GNU Lesser General Public License',
    ];
    if (!licenseTerms.every((term) => authors.includes(term))) {
      throw new Error(`r-efi AUTHORS does not contain all declared license terms for ${pkg.version}`);
    }
    files.add(authorsFile);
  }
  if (files.size === 0) throw new Error(`No license or notice text found for Rust dependency ${pkg.name} ${pkg.version}`);
  return [...files].sort();
}

function packageNotices(pkg: CargoPackage): string[] {
  return packageLicenseFiles(pkg).map((file) =>
    `Rust dependency: ${pkg.name} v${pkg.version}\nFile: ${basename(file)}\n\n${readFileSync(file, 'utf8')}\n`);
}

export { cargoDependencyPackages, packageNotices, selectRustPackages };
