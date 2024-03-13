#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" &>/dev/null && pwd)"
MANIFEST_PATH="${SCRIPT_DIR}/Cargo.toml"

clear
cargo run --manifest-path="${MANIFEST_PATH}" --release --bin generate_peg_in_hole_known
