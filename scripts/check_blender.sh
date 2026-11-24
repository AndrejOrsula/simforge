#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
blr_root="${SIMFORGE_BLR_ROOT:-${repo_root}/../blr}"
# Default image: the runtime stage of BLR's .docker/Dockerfile.wheel, tagged as below.
image="${1:-blr-wheel-runtime:5.2.2}"
toolchain_cargo="$(rustup which --toolchain 1.100.0 cargo)"
toolchain_root="$(cd "$(dirname "${toolchain_cargo}")/.." && pwd)"
cargo_home="${CARGO_HOME:-${HOME}/.cargo}"
usd_python_root="${repo_root}/target/usd-python313"
blender_cpus="${SIMFORGE_BLENDER_CPUS:-4}"
blender_memory="${SIMFORGE_BLENDER_MEMORY:-16g}"
blender_build_jobs="${SIMFORGE_BLENDER_BUILD_JOBS:-2}"

if [[ ! "${blender_cpus}" =~ ^([0-9]+([.][0-9]+)?|[.][0-9]+)$ || -z "${blender_cpus//[.0]/}" ]]; then
    printf 'SIMFORGE_BLENDER_CPUS must be a positive decimal number; got %s.\n' "${blender_cpus}" >&2
    exit 2
fi
if [[ ! "${blender_memory}" =~ ^[1-9][0-9]*([bBkKmMgGtTpP]([iI]?[bB])?)?$ ]]; then
    printf 'SIMFORGE_BLENDER_MEMORY must be a positive Docker memory size (for example 16g); got %s.\n' "${blender_memory}" >&2
    exit 2
fi
if [[ ! "${blender_build_jobs}" =~ ^[1-9][0-9]*$ ]]; then
    printf 'SIMFORGE_BLENDER_BUILD_JOBS must be a positive integer; got %s.\n' "${blender_build_jobs}" >&2
    exit 2
fi

if ! blr_root="$(cd "${blr_root}" 2>/dev/null && pwd -P)"; then
    printf 'BLR source directory not found at %s.\n' "${SIMFORGE_BLR_ROOT:-${repo_root}/../blr}" >&2
    exit 2
fi

if [[ ! -f "${blr_root}/crates/blr/Cargo.toml" ]]; then
    printf 'BLR manifest required at %s/crates/blr/Cargo.toml.\n' "${blr_root}" >&2
    exit 2
fi
blr_version="$(awk '$0 == "[package]" { in_package=1; next } /^\[/ { in_package=0 } in_package && $1 == "version" && $2 == "=" { gsub(/"/, "", $3); print $3; exit }' "${blr_root}/crates/blr/Cargo.toml")"
if [[ "${blr_version}" != 0.2.0 ]]; then
    printf 'BLR manifest at %s/crates/blr/Cargo.toml must declare version 0.2.0; got %s.\n' "${blr_root}" "${blr_version:-missing version}" >&2
    exit 2
fi
if ! command -v docker >/dev/null 2>&1; then
    printf 'Docker is required for Blender checks.\n' >&2
    exit 2
fi
if [[ ! -d "${toolchain_root}/lib/rustlib" ]]; then
    printf 'Rust 1.100.0 toolchain not found at %s.\n' "${toolchain_root}" >&2
    exit 2
fi
if [[ ! -d "${cargo_home}/registry" ]]; then
    printf 'Cargo registry cache not found at %s/registry.\n' "${cargo_home}" >&2
    exit 2
fi
if [[ ! -d "${usd_python_root}/pxr" ]]; then
    printf 'USD Python runtime not found at %s/pxr. Prepare the usd-core 26.11 CPython 3.13 runtime before running these checks.\n' "${usd_python_root}" >&2
    exit 2
fi

target_root="${repo_root}/target/blender"
results_root="${repo_root}/target/blender-results"
for output_dir in "${repo_root}/target" "${target_root}" "${results_root}"; do
    if [[ -L "${output_dir}" ]]; then
        printf 'Blender output path must not be a symlink: %s.\n' "${output_dir}" >&2
        exit 2
    fi
done
mkdir -p "${target_root}" "${results_root}"

docker_env=(
    --env "SIMFORGE_BLENDER_LIVE_TIMEOUT=${SIMFORGE_BLENDER_LIVE_TIMEOUT:-300}"
    --env SIMFORGE_LIVE_OUTPUT=/workspace/simforge/target/blender-results
    --env "CARGO_BUILD_JOBS=${blender_build_jobs}"
)
if [[ -n "${SIMFORGE_BLENDER_TEST_FILTER:-}" ]]; then
    docker_env+=(--env "SIMFORGE_BLENDER_TEST_FILTER=${SIMFORGE_BLENDER_TEST_FILTER}")
fi

# Record the container ID so an interrupted run can be cleaned up by ID, then
# remove the container if it outlived the Docker CLI and assert it is gone.
run_dir="$(mktemp -d "${results_root}/check-run.XXXXXXXX")"
cid_file="${run_dir}/container.id"
container_present() {
    [[ -n "$(docker container ls --all --quiet --no-trunc --filter "id=$1")" ]]
}
cleanup_container() {
    local status=$?
    trap - EXIT
    if [[ -s "${cid_file}" ]]; then
        local container_id
        container_id="$(<"${cid_file}")"
        if container_present "${container_id}"; then
            docker rm --force "${container_id}" >/dev/null 2>&1 || :
        fi
        if container_present "${container_id}"; then
            printf 'Blender check container %s is still present.\n' "${container_id}" >&2
            status=125
        else
            printf 'Blender check container %s is absent (ID file %s).\n' "${container_id}" "${cid_file}" >&2
        fi
    fi
    exit "${status}"
}
trap cleanup_container EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

docker run --rm \
    --cidfile "${cid_file}" \
    --label simforge.check=blender \
    --cpus "${blender_cpus}" \
    --memory "${blender_memory}" \
    --memory-swap "${blender_memory}" \
    --shm-size 1g \
    --user "$(id -u):$(id -g)" \
    "${docker_env[@]}" \
    --network none \
    --volume "${repo_root}:/workspace/simforge:ro" \
    --volume "${target_root}:/workspace/simforge/target/blender:rw" \
    --volume "${results_root}:/workspace/simforge/target/blender-results:rw" \
    --volume "${blr_root}:/workspace/blr:ro" \
    --volume "${toolchain_root}:/opt/simforge-rust:ro" \
    --volume "${cargo_home}/registry:/tmp/cargo-home/registry:ro" \
    --volume "${usd_python_root}:/opt/usd-python313:ro" \
    --workdir /workspace/simforge \
    "${image}" \
    bash scripts/blender_runtime.sh
