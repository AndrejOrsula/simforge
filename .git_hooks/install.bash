#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")" &>/dev/null && pwd)"
REPOSITORY_DIR="$(dirname "${SCRIPT_DIR}")"

if ! command -v pre-commit >/dev/null 2>&1; then
    pip install --user pre-commit
fi

cd "${REPOSITORY_DIR}"
pre-commit install --install-hooks --config "${REPOSITORY_DIR}/.pre-commit-config.yaml"
cd -
