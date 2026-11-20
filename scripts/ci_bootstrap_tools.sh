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
        rustup_init_sha256=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
        uv_sha256=bf65ac1a0af10f92c522d91ac096c7c0a39657647b155577e7836c2cbbb4526c
        node_platform=linux-x64
        node_sha256=518674de2b621728a5e4486f5fb3b7d2900bb3cc4aa97969edaa463db99f9778
        chromium_platform=linux64
        chromium_sha256=370601106c1b5619aae5f06f7a3fdc60836486135934779461e2a208d777f596
        ;;
    Linux/aarch64)
        host_triple=aarch64-unknown-linux-gnu
        rustup_init_sha256=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282
        uv_sha256=14590f644805a6234ffe071154340669e38137f38e60aa9629690119704107d2
        node_platform=linux-arm64
        node_sha256=80a330b35415382878df18d41afbd106ea89bfb3be0087d6608e289a14c5cc7d
        chromium_platform=linux-arm64
        chromium_sha256=4a9ea5f9422e268fff9df19908365b6d1e92da154607d0f90c7138cf6c42ce38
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
        rust_toolchains=(1.100.0 1.92.0)
        python_versions=(3.13)
        ;;
    web)
        if [[ $# -ne 1 ]]; then
            printf 'web mode does not accept a Python version\n' >&2
            exit 2
        fi
        rust_toolchains=(1.100.0)
        python_versions=()
        ;;
    python)
        if [[ $# -ne 2 || ( "$2" != 3.10 && "$2" != 3.13 ) ]]; then
            printf 'python mode requires version 3.10 or 3.13\n' >&2
            exit 2
        fi
        rust_toolchains=(1.100.0)
        python_versions=("$2")
        ;;
    *) printf 'unknown bootstrap mode: %s\n' "$mode" >&2; exit 2 ;;
esac

mkdir -p "$CI_ROOT/tools/bin" "$CARGO_HOME" "$RUSTUP_HOME" "$UV_CACHE_DIR" \
    "$UV_PYTHON_INSTALL_DIR" "$UV_PYTHON_BIN_DIR" "$PIP_CACHE_DIR" "$TMPDIR" "$XDG_CACHE_HOME"

export PATH="$CARGO_HOME/bin:$CI_ROOT/tools/bin:$PATH"
rustup_init="$CI_ROOT/tools/rustup-init"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    "https://static.rust-lang.org/rustup/archive/1.29.3/$host_triple/rustup-init" \
    -o "$rustup_init"
printf '%s  %s\n' \
    "$rustup_init_sha256" "$rustup_init" \
    > "$CI_ROOT/tools/rustup-init.sha256"
sha256sum --check --strict "$CI_ROOT/tools/rustup-init.sha256"
chmod 700 "$rustup_init"
"$rustup_init" -y --no-modify-path --profile minimal --default-toolchain none
rustup set auto-self-update disable
for toolchain in "${rust_toolchains[@]}"; do
    if [[ "$toolchain" == 1.100.0 ]]; then
        rustup toolchain install "$toolchain" --profile minimal --component rustfmt --component clippy
    else
        rustup toolchain install "$toolchain" --profile minimal
    fi
    rustc +"$toolchain" --version
    cargo +"$toolchain" --version
done
rustfmt +1.100.0 --version
cargo +1.100.0 clippy --version

uv_archive="$CI_ROOT/tools/uv-$host_triple.tar.gz"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    "https://releases.astral.sh/github/uv/releases/download/0.13.10/uv-$host_triple.tar.gz" \
    -o "$uv_archive"
printf '%s  %s\n' \
    "$uv_sha256" "$uv_archive" \
    > "$CI_ROOT/tools/uv.sha256"
sha256sum --check --strict "$CI_ROOT/tools/uv.sha256"
tar -xzf "$uv_archive" -C "$CI_ROOT/tools"
install -m 755 "$CI_ROOT/tools/uv-$host_triple/uv" "$CI_ROOT/tools/bin/uv"
uv --version

node_bin=
if [[ "$mode" == web ]]; then
    node_archive="$CI_ROOT/tools/node-v26.13.1-$node_platform.tar.gz"
    curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
        "https://nodejs.org/dist/v26.13.1/node-v26.13.1-$node_platform.tar.gz" \
        -o "$node_archive"
    printf '%s  %s\n' \
        "$node_sha256" "$node_archive" \
        > "$CI_ROOT/tools/node.sha256"
    sha256sum --check --strict "$CI_ROOT/tools/node.sha256"
    tar -xzf "$node_archive" -C "$CI_ROOT/tools"
    node_bin="$CI_ROOT/tools/node-v26.13.1-$node_platform/bin"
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
    chromium_version=159.0.8154.6
    chromium_archive="$CI_ROOT/tools/chrome-$chromium_platform.zip"
    curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
        "https://storage.googleapis.com/chrome-for-testing-public/$chromium_version/$chromium_platform/chrome-$chromium_platform.zip" \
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
