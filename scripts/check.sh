#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"
python="${PYTHON:-python3}"
"${python}" -B scripts/check_dependency_exceptions.py
"${python}" -B -m unittest scripts.tests.test_dependency_exceptions
"${python}" -B -m unittest scripts.tests.test_build_foundry_catalog
"${python}" -B -m unittest scripts.tests.test_check_rust_style
"${python}" -B scripts/check_rust_style.py
cargo fmt --all --check
cargo test --workspace --locked
cargo test --workspace --doc --locked
cargo doc --workspace --no-deps --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo deny --locked check
cargo deny --manifest-path crates/simforge_py/Cargo.toml --config deny.toml --locked check
