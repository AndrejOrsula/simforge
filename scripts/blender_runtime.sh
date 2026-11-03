#!/usr/bin/env bash
set -euo pipefail

export PATH="/opt/simforge-rust/bin:${PATH}"
export RUSTC=/opt/simforge-rust/bin/rustc
export CARGO_HOME=/tmp/cargo-home
export CARGO_TARGET_DIR=/workspace/simforge/target/blender
export PYTHONPATH="/opt/usd-python313${PYTHONPATH:+:${PYTHONPATH}}"
export XDG_CONFIG_HOME="${CARGO_TARGET_DIR}/config"
export XDG_CACHE_HOME="${CARGO_TARGET_DIR}/cache"
export XDG_DATA_HOME="${CARGO_TARGET_DIR}/data"

mkdir -p "${XDG_CONFIG_HOME}" "${XDG_CACHE_HOME}" "${XDG_DATA_HOME}"

rustc --version | grep -F "rustc 1.99.1 "
python3 -c 'import bpy, sys; assert bpy.app.version == (5, 2, 2), bpy.app.version; assert sys.version_info[:3] == (3, 13, 16), sys.version'
python3 -c 'from pxr import UsdUtils; print("USD import closure runtime:", UsdUtils.__name__)'

if [[ -n "${SIMFORGE_BLENDER_TEST_FILTER:-}" ]]; then
    python3 scripts/run_blender_live_tests.py
    exit 0
fi

cargo test --offline --locked -p simforge_blender -- --test-threads=1
cargo test --offline --locked -p simforge --features blender --lib --test workflows
cargo build --offline --locked -p simforge --features blender --bin simforge
python3 scripts/run_blender_live_tests.py
python3 scripts/blender_cli_smoke.py
