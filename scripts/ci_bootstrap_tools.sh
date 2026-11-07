#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
    printf 'usage: %s rust | python <3.10|3.13> | web\n' "$0" >&2
    exit 2
fi

# Pinned downloads per runner architecture: x86_64 or aarch64.
case "$(uname -s)/$(uname -m)" in
    Linux/x86_64)
        host_triple=x86_64-unknown-linux-gnu
        rustup_init_sha256=5be191e8c70a5007074254cb74d78dbfdd25cd5a61c27de7b8e5410122ec24f4
        uv_sha256=e4f169ec380f1793b898a6f1fcbacd22db25cf7ca0349a6e96ffb85b69998d04
        node_platform=linux-x64
        node_sha256=44836872d9aec49f1e6b52a9a922872db9a2b02d235a616a5681b6a85fec8d89
        chromium_platform=linux64
        chromium_sha256=43fd31766c7533a02dda2ded5ad50c2f861cd5400be7509c0abad71129f79d79
        ;;
    Linux/aarch64)
        host_triple=aarch64-unknown-linux-gnu
        rustup_init_sha256=a9c168dbea81a84671c6b7a5c1795cb0eb699020110d107ddfca427bd797e697
        uv_sha256=611ff684f193a84d2fdad29c5f12505d02ece94984c7c982cdde950eba5c95b9
        node_platform=linux-arm64
        node_sha256=73afc234d558c24919875f51c2d1ea002a2ada4ea6f83601a383869fefa64eed
        chromium_platform=linux-arm64
        chromium_sha256=910a12fff6170202195f72ef3d353801c7063d301ab80b1f51b77d791fda60ce
        ;;
    *)
        printf 'CI tool bootstrap supports x86_64 and aarch64 Linux only (got %s %s).\n' "$(uname -s)" "$(uname -m)" >&2
        exit 2
        ;;
esac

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
    web)
        if [[ $# -ne 1 ]]; then
            printf 'web mode does not accept a Python version\n' >&2
            exit 2
        fi
        rust_toolchains=(1.99.1)
        python_versions=()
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
rustup_init="$CI_ROOT/tools/rustup-init"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    "https://static.rust-lang.org/rustup/archive/1.29.2/$host_triple/rustup-init" \
    -o "$rustup_init"
printf '%s  %s\n' \
    "$rustup_init_sha256" "$rustup_init" \
    > "$CI_ROOT/tools/rustup-init.sha256"
sha256sum --check --strict "$CI_ROOT/tools/rustup-init.sha256"
chmod 700 "$rustup_init"
"$rustup_init" -y --no-modify-path --profile minimal --default-toolchain none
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

uv_archive="$CI_ROOT/tools/uv-$host_triple.tar.gz"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    "https://github.com/astral-sh/uv/releases/download/0.13.3/uv-$host_triple.tar.gz" \
    -o "$uv_archive"
printf '%s  %s\n' \
    "$uv_sha256" "$uv_archive" \
    > "$CI_ROOT/tools/uv.sha256"
sha256sum --check --strict "$CI_ROOT/tools/uv.sha256"
tar -xzf "$uv_archive" -C "$CI_ROOT/tools"
install -m 755 "$CI_ROOT/tools/uv-$host_triple/uv" "$CI_ROOT/tools/bin/uv"
install -m 755 "$CI_ROOT/tools/uv-$host_triple/uvx" "$CI_ROOT/tools/bin/uvx"
uv --version
uvx --version

node_bin=
if [[ "$mode" == web ]]; then
    node_archive="$CI_ROOT/tools/node-v24.15.0-$node_platform.tar.gz"
    curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
        "https://nodejs.org/dist/v24.15.0/node-v24.15.0-$node_platform.tar.gz" \
        -o "$node_archive"
    printf '%s  %s\n' \
        "$node_sha256" "$node_archive" \
        > "$CI_ROOT/tools/node.sha256"
    sha256sum --check --strict "$CI_ROOT/tools/node.sha256"
    tar -xzf "$node_archive" -C "$CI_ROOT/tools"
    node_bin="$CI_ROOT/tools/node-v24.15.0-$node_platform/bin"
    export PATH="$node_bin:$PATH"
    node --version
    npm --version
fi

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

if [[ "$mode" == web ]]; then
    # The Chrome for Testing build locked playwright-core expects; web.yml checks the match.
    chromium_version=156.0.8078.4
    chromium_archive="$CI_ROOT/tools/chrome-$chromium_platform.zip"
    curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
        "https://cdn.playwright.dev/builds/cft/$chromium_version/$chromium_platform/chrome-$chromium_platform.zip" \
        -o "$chromium_archive"
    printf '%s  %s\n' \
        "$chromium_sha256" "$chromium_archive" \
        > "$CI_ROOT/tools/chromium.sha256"
    sha256sum --check --strict "$CI_ROOT/tools/chromium.sha256"
    uv run --no-project --managed-python --python 3.13 python scripts/ci_extract_zip.py \
        "$chromium_archive" "$CI_ROOT/tools/chromium"
    rm -- "$chromium_archive"
    chrome_bin="$CI_ROOT/tools/chromium/chrome-$chromium_platform/chrome"
    test -x "$chrome_bin"
    printf 'CHROME_BIN=%s\nCHROMIUM_VERSION=%s\n' "$chrome_bin" "$chromium_version" >> "$GITHUB_ENV"
fi

printf '%s\n' "$CARGO_HOME/bin" "$CI_ROOT/tools/bin" >> "$GITHUB_PATH"
if [[ "$mode" == web ]]; then
    printf '%s\n' "$node_bin" >> "$GITHUB_PATH"
    printf 'CI provisioned Rust under %s and Node under %s.\n' "$RUSTUP_HOME" "$node_bin" >> "$GITHUB_STEP_SUMMARY"
else
    printf 'CI provisioned Rust under %s and Python under %s.\n' \
        "$RUSTUP_HOME" "$UV_PYTHON_INSTALL_DIR" >> "$GITHUB_STEP_SUMMARY"
fi
