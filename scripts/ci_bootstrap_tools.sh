#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
    printf 'usage: %s rust | python <3.10|3.13>\n' "$0" >&2
    exit 2
fi

: "${GITHUB_WORKSPACE:?GITHUB_WORKSPACE is required}"
: "${GITHUB_ENV:?GITHUB_ENV is required}"
: "${GITHUB_PATH:?GITHUB_PATH is required}"
: "${CI_ROOT:?CI_ROOT is required}"
: "${CARGO_HOME:?CARGO_HOME is required}"
: "${CARGO_TARGET_DIR:?CARGO_TARGET_DIR is required}"
: "${PIP_CACHE_DIR:?PIP_CACHE_DIR is required}"
: "${RUSTUP_HOME:?RUSTUP_HOME is required}"
: "${TMPDIR:?TMPDIR is required}"
: "${UV_CACHE_DIR:?UV_CACHE_DIR is required}"
: "${UV_PYTHON_INSTALL_DIR:?UV_PYTHON_INSTALL_DIR is required}"
: "${UV_PYTHON_BIN_DIR:?UV_PYTHON_BIN_DIR is required}"
: "${XDG_CACHE_HOME:?XDG_CACHE_HOME is required}"

case "$CI_ROOT" in
    "$GITHUB_WORKSPACE"/.ci/*) ;;
    *) printf 'Refusing unexpected CI_ROOT: %s\n' "$CI_ROOT" >&2; exit 2 ;;
esac
if [[ -L "$GITHUB_WORKSPACE/.ci" || -L "$CI_ROOT" ]]; then
    printf 'Refusing symlink in CI workspace path: %s\n' "$CI_ROOT" >&2
    exit 2
fi
workspace_real="$(realpath -e -- "$GITHUB_WORKSPACE")"
ci_root_real="$(realpath -e -- "$CI_ROOT")"
case "$ci_root_real" in
    "$workspace_real"/.ci/*) ;;
    *) printf 'Refusing CI_ROOT outside real workspace .ci directory: %s\n' "$ci_root_real" >&2; exit 2 ;;
esac
for owned_path in "$CARGO_HOME" "$CARGO_TARGET_DIR" "$PIP_CACHE_DIR" "$RUSTUP_HOME" "$TMPDIR" "$UV_CACHE_DIR" "$UV_PYTHON_INSTALL_DIR" "$UV_PYTHON_BIN_DIR" "$XDG_CACHE_HOME"; do
    case "$owned_path" in
        "$CI_ROOT"/*) ;;
        *) printf 'Refusing non-job-owned tool path: %s\n' "$owned_path" >&2; exit 2 ;;
    esac
done

mode="$1"
case "$mode" in
    rust)
        if [[ $# -ne 1 ]]; then
            printf 'rust mode does not accept a Python version\n' >&2
            exit 2
        fi
        rust_toolchains=(1.99.1 1.92.0)
        python_versions=(3.13)
        ;;
    python)
        if [[ $# -ne 2 || ( "$2" != 3.10 && "$2" != 3.13 ) ]]; then
            printf 'python mode requires version 3.10 or 3.13\n' >&2
            exit 2
        fi
        rust_toolchains=(1.99.1)
        python_versions=("$2")
        ;;
    *) printf 'unknown bootstrap mode: %s\n' "$mode" >&2; exit 2 ;;
esac

mkdir -p "$CI_ROOT/tools/bin" "$CARGO_HOME" "$RUSTUP_HOME" "$UV_CACHE_DIR" \
    "$UV_PYTHON_INSTALL_DIR" "$UV_PYTHON_BIN_DIR" "$PIP_CACHE_DIR" "$TMPDIR" "$XDG_CACHE_HOME"

export PATH="$CARGO_HOME/bin:$CI_ROOT/tools/bin:$PATH"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    https://sh.rustup.rs -o "$CI_ROOT/tools/rustup-init.sh"
sh "$CI_ROOT/tools/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain none
rustup set auto-self-update disable
for toolchain in "${rust_toolchains[@]}"; do
    if [[ "$toolchain" == 1.99.1 ]]; then
        rustup toolchain install "$toolchain" --profile minimal --component rustfmt --component clippy
    else
        rustup toolchain install "$toolchain" --profile minimal
    fi
    rustc +"$toolchain" --version
    cargo +"$toolchain" --version
done
rustfmt +1.99.1 --version
cargo +1.99.1 clippy --version

curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    https://releases.astral.sh/github/uv/releases/download/0.13.3/uv-installer.sh |
env UV_UNMANAGED_INSTALL="$CI_ROOT/tools/bin" sh
uv --version

export UV_MANAGED_PYTHON=1
for python_version in "${python_versions[@]}"; do
    uv python install "$python_version"
    python_bin="$UV_PYTHON_BIN_DIR/python$python_version"
    "$python_bin" --version
    python_libdir="$($python_bin -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')"
    if [[ -z "$python_libdir" || ! -d "$python_libdir" ]]; then
        printf 'Managed Python %s returned invalid LIBDIR: %s\n' "$python_version" "$python_libdir" >&2
        exit 2
    fi
    python_tree_real="$(realpath -e -- "$UV_PYTHON_INSTALL_DIR")"
    python_libdir_real="$(realpath -e -- "$python_libdir")"
    case "$python_libdir_real" in
        "$python_tree_real"/*) ;;
        *) printf 'Managed Python %s LIBDIR is outside its owned install tree: %s\n' "$python_version" "$python_libdir_real" >&2; exit 2 ;;
    esac
    if [[ -n "${LD_LIBRARY_PATH:-}" ]]; then
        printf 'LD_LIBRARY_PATH=%s:%s\n' "$python_libdir_real" "$LD_LIBRARY_PATH" >> "$GITHUB_ENV"
    else
        printf 'LD_LIBRARY_PATH=%s\n' "$python_libdir_real" >> "$GITHUB_ENV"
    fi
    printf '%s\n' "$UV_PYTHON_BIN_DIR" >> "$GITHUB_PATH"
    printf 'PYO3_PYTHON=%s\n' "$python_bin" >> "$GITHUB_ENV"
    if [[ "$mode" == python ]]; then
        printf 'PYTHON_BIN=%s\n' "$python_bin" >> "$GITHUB_ENV"
    fi
done

printf '%s\n' "$CARGO_HOME/bin" "$CI_ROOT/tools/bin" >> "$GITHUB_PATH"
printf 'CI provisioned Rust under %s and Python under %s.\n' "$RUSTUP_HOME" "$UV_PYTHON_INSTALL_DIR" >> "$GITHUB_STEP_SUMMARY"
