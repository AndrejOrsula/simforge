ARG BASE_IMAGE_NAME=ubuntu
ARG BASE_IMAGE_TAG=jammy
FROM ${BASE_IMAGE_NAME}:${BASE_IMAGE_TAG} AS base

### Use bash as the default shell
SHELL ["/bin/bash", "-c"]

### Configure the workspace
ARG HOME="/root"
ARG WORKSPACE="${HOME}/ws"
ENV WORKSPACE="${WORKSPACE}"
WORKDIR ${WORKSPACE}

### Install essentials
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        git && \
    rm -rf /var/lib/apt/lists/*

### Install GL requirements
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
        libegl1-mesa-dev \
        libgl1-mesa-dev \
        libgles2-mesa-dev \
        libglvnd-dev && \
    rm -rf /var/lib/apt/lists/*

### Install Python
ARG PYTHON_VERSION=3.10
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
        "python${PYTHON_VERSION}" \
        "python${PYTHON_VERSION}-dev" \
        "python${PYTHON_VERSION%%.*}-pip" && \
    rm -rf /var/lib/apt/lists/*

### Install Rust
ARG RUST_VERSION=1.70
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain "${RUST_VERSION}" --profile minimal
SHELL ["/bin/bash", "-c"]
ENV PATH="${HOME}/.cargo/bin:${PATH}"

### Install maturin
ARG MATURIN_VERSION=^1.1
RUN cargo install maturin --locked --version "${MATURIN_VERSION}"

### Install Blender as a Python module
ARG INSTALL_BPY=true
ARG BPY_VERSION=3.6.0
RUN if [[ "${INSTALL_BPY,,}" = true ]]; then \
        apt-get update && \
        DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
            libdbus-1-dev \
            libsm6 \
            libxcursor-dev \
            libxi-dev \
            libxinerama-dev \
            libxkbcommon-dev \
            libxrandr-dev \
            libxxf86vm-dev && \
        rm -rf /var/lib/apt/lists/* && \
        python3 -m pip install --no-cache-dir bpy=="${BPY_VERSION}" ; \
    fi

### Install Blender application
ARG INSTALL_BLENDER=true
ARG BLENDER_VERSION="${BPY_VERSION}"
RUN if [[ "${INSTALL_BLENDER,,}" = true ]]; then \
        apt-get update && \
        DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
            libdbus-1-dev \
            libsm6 \
            libxcursor-dev \
            libxi-dev \
            libxinerama-dev \
            libxkbcommon-dev \
            libxrandr-dev \
            libxxf86vm-dev && \
        rm -rf /var/lib/apt/lists/* && \
        curl -L "https://download.blender.org/release/Blender${BLENDER_VERSION%.*}/blender-${BLENDER_VERSION}-linux-x64.tar.xz" -o blender.tar.xz && \
        tar -xf blender.tar.xz && \
        rm blender.tar.xz && \
        mv "blender-${BLENDER_VERSION}-linux-x64" /opt/blender && \
        ln -s /opt/blender/blender /usr/local/bin/blender ; \
    fi

### Copy the source
COPY . "${WORKSPACE}"

### Build the project
# hadolint ignore=DL3013,SC2102
RUN cargo build --release && \
    python3 -m pip install --no-cache-dir "${WORKSPACE}"[test]
