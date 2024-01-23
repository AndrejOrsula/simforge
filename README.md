# SimForge: Procedural Environments for Robot Learning

<p align="left">
  <a href="https://crates.io/crates/simforge">                                     <img alt="crates.io"  src="https://img.shields.io/crates/v/simforge.svg"></a>
  <a href="https://docs.rs/simforge">                                              <img alt="docs.rs"    src="https://docs.rs/simforge/badge.svg"></a>
  <!-- <a href="https://pypi.org/project/simforge/">                                    <img alt="pypi.org"   src="https://img.shields.io/pypi/v/simforge.svg"></a> -->
  <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/rust.yml">   <img alt="Rust"       src="https://github.com/AndrejOrsula/simforge/actions/workflows/rust.yml/badge.svg"></a>
  <!-- <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/python.yml"> <img alt="Python"     src="https://github.com/AndrejOrsula/simforge/actions/workflows/python.yml/badge.svg"></a> -->
  <a href="https://github.com/AndrejOrsula/simforge/actions/workflows/docker.yml"> <img alt="Docker"     src="https://github.com/AndrejOrsula/simforge/actions/workflows/docker.yml/badge.svg"></a>
  <a href="https://deps.rs/repo/github/AndrejOrsula/simforge">                     <img alt="deps.rs"    src="https://deps.rs/repo/github/AndrejOrsula/simforge/status.svg"></a>
  <a href="https://codecov.io/gh/AndrejOrsula/simforge">                           <img alt="codecov.io" src="https://codecov.io/gh/AndrejOrsula/simforge/branch/main/graph/badge.svg"></a>
</p>

```bash
sudo apt update && sudo apt install -y libarchive-dev libx11-dev xorg-dev libglfw3-dev libgl1-mesa-dev libglu1-mesa-dev pybind11-dev nvidia-cuda-dev libilmbase-dev
pip install bpy==3.6.0
```

SimForge is a framework for the procedural generation of simulation environments. It is primarily suitable for robot learning research, but it is versatile enough to be used for other purposes as well.

## Overview

The workspace contains these packages:

- **[simforge](simforge):** Core library
- **[simforge_assembly](simforge_assembly):** Environments for robotic assembly
- **[simforge_assets](simforge_assets):** Standard assets
- **[simforge_cli](simforge_cli):** CLI tool
- **[simforge_derive](simforge_derive):** Derive macros
- **[simforge_envs](simforge_envs):** Standard environments and tasks
- **[simforge_format](simforge_format):** Supported description formats
- **[simforge_cli](simforge_cli):** GUI application
- **[simforge_py](simforge_py):** Python module

## Instructions

<details open>
<summary><h3><a href="#-rust"><img src="https://rustacean.net/assets/rustacean-flat-noshadow.svg" width="16" height="16"></a> Rust</h3></summary>

Add `simforge` as a Rust dependency to your [`Cargo.toml`](https://doc.rust-lang.org/cargo/reference/manifest.html) manifest.

<!-- TODO[doc]: Update Cargo.toml dependency once the package is published on https://crates.io -->

```toml
[dependencies]
simforge = { git = "https://github.com/AndrejOrsula/simforge.git" }
```

**Examples:** [`simforge/examples/`](simforge/examples/)

</details>

<details open>
<summary><h3><a href="#-python"><img src="https://www.svgrepo.com/show/354238/python.svg" width="16" height="16"></a> Python</h3></summary>

> The Python module requires Rust and Cargo to compile extensions. Install them through your package manager or via <https://rustup.rs>.

Compile and install the `simforge` Python module by installing this project with [`pip`](https://pypi.org/project/pip).

```bash
pip install git+https://github.com/AndrejOrsula/simforge.git
```

**Examples:** [`simforge_py/examples/`](simforge_py/examples/)

</details>

<details open>
<summary><h3><a href="#-cli-tool"><img src="https://www.svgrepo.com/show/353478/bash-icon.svg" width="16" height="16"></a> CLI tool</h3></summary>

Install the `simforge` executable with `cargo`.

```bash
cargo install --locked simforge_cli
```

Afterwards, run the `simforge` executable.

```bash
# Pass `--help` to show the usage and available options
simforge
```

</details>

<details>
<summary><h3><a href="#-docker"><img src="https://www.svgrepo.com/show/448221/docker.svg" width="16" height="16"></a> Docker</h3></summary>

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

As an alternative, users familiar with [Dev Containers](https://code.visualstudio.com/docs/devcontainers/containers) can modify the included [`.devcontainer/devcontainer.json`](.devcontainer/devcontainer.json) to their needs. For convenience, [`.devcontainer/open.bash`](.devcontainer/open.bash) script is available to open this repository as a Dev Container in VS Code.

```bash
.devcontainer/open.bash
```

#### Join Container

To join a running Docker container from another terminal, you can use [`.docker/join.bash`](.docker/join.bash) as shown below.

```bash
.docker/join.bash ${CMD:-bash}
```

</details>

## License

This project is dual-licensed to be compatible with the Rust project, under either the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licenses.

## Contributing

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
