#!/usr/bin/env bash
set -e

clear
XLA_PYTHON_CLIENT_MEM_FRACTION=0.7 cargo run --release --bin peg_in_hole_dreamerv3_parallel
