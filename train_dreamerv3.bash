#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" &>/dev/null && pwd)"
MANIFEST_PATH="${SCRIPT_DIR}/Cargo.toml"

clear
XLA_PYTHON_CLIENT_MEM_FRACTION=0.875 cargo run --manifest-path="${MANIFEST_PATH}" --release --bin peg_in_hole_dreamerv3
