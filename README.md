# SimForge: Procedural Environments for Robot Learning

<p align="left">
  <!-- TODO[doc]: Enable shield once Rust crate is published on https://crates.io -->
  <!-- <a href="https://crates.io/crates/simforge">                                     <img alt="crates.io" src="https://img.shields.io/crates/v/simforge.svg"></a> -->
  <!-- TODO[doc]: Enable shield once Python module is published on https://pypi.org -->
  <!-- <a href="https://pypi.org/project/simforge">                                     <img alt="PyPi"      src="https://img.shields.io/pypi/v/simforge.svg"></a> -->
  <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/rust.yml">   <img alt="Rust"      src="https://github.com/AndrejOrsula/simforge/actions/workflows/rust.yml/badge.svg"></a>
  <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/python.yml"> <img alt="Python"    src="https://github.com/AndrejOrsula/simforge/actions/workflows/python.yml/badge.svg"></a>
  <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/docker.yml"> <img alt="Docker"    src="https://github.com/AndrejOrsula/simforge/actions/workflows/docker.yml/badge.svg"></a>
  <a href="https://codecov.io/gh/AndrejOrsula/simforge">                           <img alt="codecov"   src="https://codecov.io/gh/AndrejOrsula/simforge/branch/main/graph/badge.svg"></a>
</p>

<!-- TODO[doc]: Update README.md -->

<!-- TODO: Instructions -->

```bash
sudo apt install -y libarchive-dev libx11-dev xorg-dev libglfw3-dev libgl1-mesa-dev libglu1-mesa-dev libpython pybind11-dev nvidia-cuda-dev
```

SimForge is a framework for the procedural generation of simulation environments suitable for robot learning.

- [Overview](#overview)
- [Instructions](#instructions)
  - [ Usage in Rust](#-usage-in-rust)
  - [ Usage in Python](#-usage-in-python)
  - [ CLI tool](#-cli-tool)
  - [ Examples, Tests, and Benchmarks](#-examples-tests-and-benchmarks)
  - [ Docker](#-docker)
    - [Build Image](#build-image)
    - [Run Container](#run-container)
    - [Run Dev Container](#run-dev-container)
    - [Join Container](#join-container)
- [License](#license)
- [Contributing](#contributing)

## Overview

The workspace contains these packages:

- **[simforge](simforge):** Core library
- **[simforge_assets](simforge_assets):** Standard assets
- **[simforge_cli](simforge_cli):** CLI tool
- **[simforge_derive](simforge_derive):** Derive macros
- **[simforge_envs](simforge_envs):** Standard environments and tasks
- **[simforge_format](simforge_format):** Supported description formats
- **[simforge_py](simforge_py):** Python module

## Instructions

### <a href="#-usage-in-rust"><img src="https://rustacean.net/assets/rustacean-flat-noshadow.svg" width="16" height="16"></a> Usage in Rust

Add `simforge` as a Rust dependency to your [`Cargo.toml`](https://doc.rust-lang.org/cargo/reference/manifest.html) manifest.

<!-- TODO[doc]: Update Cargo.toml dependency once the package is published on https://crates.io -->

```toml
[dependencies]
simforge = { git = "https://github.com/AndrejOrsula/simforge.git" }
```

**Examples:** [`simforge/examples/`](simforge/examples/)

### <a href="#-usage-in-python"><img src="https://www.svgrepo.com/show/354238/python.svg" width="16" height="16"></a> Usage in Python

> The Python module requires Rust and Cargo to compile extensions. Install them through your package manager or via <https://rustup.rs>.

Compile and install the `simforge` Python module by installing this project with [`pip`](https://pypi.org/project/pip).

```bash
pip3 install git+https://github.com/AndrejOrsula/simforge.git
```

**Examples:** [`simforge_py/examples/`](simforge_py/examples/)

### <a href="#-cli-tool"><img src="https://www.svgrepo.com/show/353478/bash-icon.svg" width="16" height="16"></a> CLI tool

After cloning the repository, use `cargo` to run the `simforge_cli` binary.

```bash
# Pass `--help` to show the usage and available options
cargo run --release --bin simforge_cli -- --help
```

### <a href="#-examples-tests-and-benchmarks"><img src="https://www.svgrepo.com/show/269868/lab.svg" width="16" height="16"></a> Examples, Tests, and Benchmarks

[Rust examples](simforge/examples/) can be run with `cargo`. [Python examples](simforge_py/examples/) can be directly interpreted.

```bash
# Rust
cargo run --release --example ${EXAMPLE}
# Python
python3 simforge_py/examples/${EXAMPLE}.py
```

Tests and benchmarks can be run with `cargo`.

> Python tests require [`pytest`](https://docs.pytest.org/) (can be installed as an optional dependency with `pip3 install .[test]`).

```bash
# Tests (`--features python` enables Python tests with `pytest`)
cargo test --features python
# Benchmarks
cargo bench
```

### <a href="#-docker"><img src="https://www.svgrepo.com/show/448221/docker.svg" width="16" height="16"></a> Docker

> To install [Docker](https://docs.docker.com/get-docker) on your system, you can run [`.docker/host/install_docker.bash`](.docker/host/install_docker.bash) to configure Docker with NVIDIA GPU support.
>
> ```bash
> .docker/host/install_docker.bash
> ```

#### Build Image

To build a new Docker image from [`Dockerfile`](Dockerfile), you can run [`.docker/build.bash`](.docker/build.bash) as shown below.

```bash
.docker/build.bash ${TAG:-latest} ${BUILD_ARGS}
```

#### Run Container

To run the Docker container, you can use [`.docker/run.bash`](.docker/run.bash) as shown below.

```bash
.docker/run.bash ${TAG:-latest} ${CMD}
```

#### Run Dev Container

To run the Docker container in a development mode (source code mounted as a volume), you can use [`.docker/dev.bash`](.docker/dev.bash) as shown below.

```bash
.docker/dev.bash ${TAG:-latest} ${CMD}
```

As an alternative, VS Code users familiar with [Dev Containers](https://code.visualstudio.com/docs/devcontainers/containers) can modify the included [`.devcontainer/devcontainer.json`](.devcontainer/devcontainer.json) to their needs. For convenience, [`.devcontainer/open.bash`](.devcontainer/open.bash) script is available to open this repository as a Dev Container in VS Code.

```bash
.devcontainer/open.bash
```

#### Join Container

To join a running Docker container from another terminal, you can use [`.docker/join.bash`](.docker/join.bash) as shown below.

```bash
.docker/join.bash ${CMD:-bash}
```

## License

This project is dual-licensed to be compatible with the Rust project, under either the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licenses.

## Contributing

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
