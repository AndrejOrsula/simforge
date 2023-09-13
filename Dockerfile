ARG BASE_IMAGE_NAME=ubuntu
ARG BASE_IMAGE_TAG=jammy

### Isaac Sim image <https://catalog.ngc.nvidia.com/orgs/nvidia/containers/isaac-sim>
ARG ISAAC_SIM_IMAGE_NAME=nvcr.io/nvidia/isaac-sim
ARG ISAAC_SIM_IMAGE_TAG=2022.2.1
FROM ${ISAAC_SIM_IMAGE_NAME}:${ISAAC_SIM_IMAGE_TAG} AS isaac_sim

### Base image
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
    git \
    gnupg && \
    rm -rf /var/lib/apt/lists/*

### Install GL requirements
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    libegl1-mesa-dev \
    libgl1-mesa-dev \
    libgles2-mesa-dev \
    libglvnd-dev && \
    rm -rf /var/lib/apt/lists/*

### Build Python 3.7 with optimizations, if requested
ARG BUILD_PYTHON=true
ARG BUILD_PYTHON_VERSION=3.7.17
RUN if [[ "${BUILD_PYTHON,,}" = true ]]; then \
    PYTHON_SRC_DIR="${HOME}/python${BUILD_PYTHON_VERSION}" && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    libdb4o-cil-dev \
    libgdm-dev \
    libncurses5-dev \
    libpcap-dev \
    libreadline-dev \
    libsqlite3-dev \
    libssl-dev \
    libtk8.6 && \
    rm -rf /var/lib/apt/lists/* && \
    curl --proto "=https" --tlsv1.2 -sSf "https://www.python.org/ftp/python/${BUILD_PYTHON_VERSION}/Python-${BUILD_PYTHON_VERSION}.tar.xz" -o "/tmp/Python-${BUILD_PYTHON_VERSION}.tar.xz" && \
    mkdir -p "${PYTHON_SRC_DIR}" && \
    tar xf "/tmp/Python-${BUILD_PYTHON_VERSION}.tar.xz" -C "${PYTHON_SRC_DIR}" --strip-components=1 && \
    rm "/tmp/Python-${BUILD_PYTHON_VERSION}.tar.xz" && \
    cd ${PYTHON_SRC_DIR} || exit && \
    "${PYTHON_SRC_DIR}/configure" --enable-shared --enable-optimizations --with-lto --prefix="/usr" && \
    make -j "$(nproc)" && \
    make install && \
    cd - || exit ; \
    fi

### Install Python
ARG PYTHON_VERSION=3.10
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    "python${PYTHON_VERSION}" \
    "python${PYTHON_VERSION}-dev" \
    "python${PYTHON_VERSION%%.*}-pip" && \
    rm -rf /var/lib/apt/lists/* && \
    ln -sf "/usr/bin/python${PYTHON_VERSION}" /usr/bin/python3

### Determine the Python to use in PyO3
ENV PYO3_PYTHON "/usr/bin/python${PYTHON_VERSION}"

### Install Rust
ARG RUST_VERSION=1.71
RUN curl --proto "=https" --tlsv1.2 -sSf "https://sh.rustup.rs" | sh -s -- -y --default-toolchain "${RUST_VERSION}" --profile minimal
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
    "python${PYTHON_VERSION}" -m pip install --no-cache-dir bpy=="${BPY_VERSION}" ; \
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
    curl --proto "=https" --tlsv1.2 -sSf "https://download.blender.org/release/Blender${BLENDER_VERSION%.*}/blender-${BLENDER_VERSION}-linux-x64.tar.xz" -o "blender.tar.xz" && \
    tar -xf "blender.tar.xz" && \
    rm "blender.tar.xz" && \
    mv "blender-${BLENDER_VERSION}-linux-x64" /opt/blender && \
    ln -s /opt/blender/blender /usr/local/bin/blender ; \
    fi

### Install Isaac Sim
ENV ISAAC_SIM_ROOT="${HOME}/isaac_sim"
# Copy from isaac_sim image
COPY --from=isaac_sim /isaac-sim "${ISAAC_SIM_ROOT}"
# Install dependencies, configure new folders and create symlinks
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    clang \
    libc++abi-dev \
    libclang-dev \
    libfontconfig1 \
    libfreetype-dev \
    libglu1-mesa \
    libsm6 \
    libstdc++-12-dev \
    libxi6 \
    libxrandr2 \
    libxt6 \
    llvm-dev \
    libarchive-dev \
    vulkan-tools && \
    rm -rf /var/lib/apt/lists/* && \
    mkdir -p /root/.nvidia-omniverse/config && \
    ln -s "${ISAAC_SIM_ROOT}/exts/omni.isaac.examples/omni/isaac/examples" "${ISAAC_SIM_ROOT}/extension_examples"
# Copy additional files from isaac_sim image
COPY --from=isaac_sim /root/.nvidia-omniverse/config /root/.nvidia-omniverse/config
COPY --from=isaac_sim /etc/vulkan/icd.d/nvidia_icd.json /etc/vulkan/icd.d/nvidia_icd.json
COPY --from=isaac_sim /etc/vulkan/icd.d/nvidia_icd.json /etc/vulkan/implicit_layer.d/nvidia_layers.json
# Expose ports for streaming
EXPOSE 47995-48012/tcp \
    47995-48012/udp \
    49000-49007/tcp \
    49000-49007/udp \
    49100/tcp \
    8011/tcp \
    8012/tcp \
    8211/tcp \
    8891/tcp \
    8899/tcp
# Configure Omniverse / Isaac Sim environment
ENV OMNI_SERVER "http://omniverse-content-production.s3-us-west-2.amazonaws.com/Assets/Isaac/${ISAAC_SIM_IMAGE_TAG}"
ENV PYTHONEXE "/usr/bin/python3.7"

### Add ROS & Gazebo apt repository
ARG INSTALL_ROS=true
ARG INSTALL_GZ=true
RUN if [[ "${INSTALL_ROS,,}" = true ]] || [[ "${INSTALL_GZ,,}" = true ]]; then \
    curl --proto "=https" --tlsv1.2 -sSf "https://raw.githubusercontent.com/ros/rosdistro/master/ros.key" -o "/usr/share/keyrings/ros-archive-keyring.gpg" && \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/ros-archive-keyring.gpg] http://packages.ros.org/ros2/ubuntu $(. /etc/os-release && echo "${UBUNTU_CODENAME}") main" > "/etc/apt/sources.list.d/ros2.list" && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    "python${PYTHON_VERSION%%.*}-argcomplete" \
    "python${PYTHON_VERSION%%.*}-colcon-common-extensions" \
    "python${PYTHON_VERSION%%.*}-vcstool" && \
    rm -rf /var/lib/apt/lists/* ; \
    fi

### Install ROS 2
ARG ROS_DISTRO=humble
ENV ROS_DISTRO=${ROS_DISTRO}
RUN if [[ "${INSTALL_ROS,,}" = true ]]; then \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    "ros-${ROS_DISTRO}-desktop" \
    "python${PYTHON_VERSION%%.*}-rosdep" && \
    rosdep init && \
    rosdep update && \
    rm -rf /var/lib/apt/lists/* ; \
    fi

### Install Gazebo
ENV GZ_ROOT="${HOME}/gz"
ARG GZ_VERSION=harmonic
ENV GZ_VERSION=${GZ_VERSION}
WORKDIR "${GZ_ROOT}"
RUN if [[ "${INSTALL_GZ,,}" = true ]]; then \
    curl --proto "=https" --tlsv1.2 -sSf "https://packages.osrfoundation.org/gazebo.gpg" -o "/usr/share/keyrings/pkgs-osrf-archive-keyring.gpg" && \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/pkgs-osrf-archive-keyring.gpg] http://packages.osrfoundation.org/gazebo/ubuntu-stable $(. /etc/os-release && echo "${UBUNTU_CODENAME}") main" > "/etc/apt/sources.list.d/gazebo-stable.list" && \
    mkdir -p "${GZ_ROOT}/src" && \
    curl --proto "=https" --tlsv1.2 -sSf "https://raw.githubusercontent.com/gazebo-tooling/gazebodistro/master/collection-${GZ_VERSION}.yaml" | \
    vcs import "${GZ_ROOT}/src"  && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    $(sort -u $(find "${GZ_ROOT}/src" -iname "packages-$(. /etc/os-release && echo "${UBUNTU_CODENAME}").apt" -o -iname "packages.apt" | grep -v "/\.git/") | sed "/gz\|sdf/d" | tr "\n" " ") && \
    rm -rf /var/lib/apt/lists/* && \
    colcon build --merge-install --symlink-install --cmake-args "-DCMAKE_BUILD_TYPE=Release" "-DBUILD_TESTING=OFF" && \
    rm -rf "${GZ_ROOT}/log" ; \
    fi


### Copy the source
# COPY . "${WORKSPACE}"

### Build the project
# TODO: Disable debug build
# hadolint ignore=DL3013,SC2102
# RUN cargo build && \
#     cargo build --release
# RUN python3 -m pip install --no-cache-dir "${WORKSPACE}"[test]

# ENV CARB_APP_PATH=
# ENV LD_LIBRARY_PATH=
