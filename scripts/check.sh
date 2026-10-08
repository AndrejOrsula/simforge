#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
blr_root="${repo_root}/../blr"

if [[ ! -f "${blr_root}/crates/blr/Cargo.toml" ]]; then
    printf 'BLR source required at %s; check out the BLR repository there.\n' "${blr_root}" >&2
    exit 2
fi
if ! grep -Eq '^version[[:space:]]*=[[:space:]]*"0\.2\.0"' "${blr_root}/crates/blr/Cargo.toml"; then
    printf 'Expected BLR crate version 0.2.0 in %s.\n' "${blr_root}/crates/blr/Cargo.toml" >&2
    exit 2
fi

cd "${repo_root}"
python="${PYTHON:-python3}"
"${python}" -B scripts/check_dependency_exceptions.py
"${python}" -B -m unittest scripts.tests.test_dependency_exceptions
"${python}" -B -m unittest scripts.tests.test_build_foundry_catalog
cargo fmt --all --check
cargo test --workspace --exclude simforge_blender --locked
cargo test --workspace --exclude simforge_blender --doc --locked
cargo doc --workspace --exclude simforge_blender --no-deps --locked
cargo clippy --workspace --exclude simforge_blender --all-targets --locked -- -D warnings
cargo deny --locked check
cargo deny --manifest-path crates/simforge_py/Cargo.toml --config deny.toml --locked check
