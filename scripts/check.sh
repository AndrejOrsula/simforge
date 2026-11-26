#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"
python="${PYTHON:-python3}"
"${python}" -B scripts/check_rust_style.py
cargo fmt --all --check
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo deny --locked check
cargo deny --manifest-path crates/simforge_py/Cargo.toml --locked check
cargo deny --manifest-path crates/simforge_web/Cargo.toml --locked check
cargo deny --manifest-path crates/simforge_blender/Cargo.toml --locked check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
