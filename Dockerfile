# TODO: This entire Dockerfile must be reworked for SimForge

### Isaac Sim image <https://catalog.ngc.nvidia.com/orgs/nvidia/containers/isaac-sim>
ARG ISAAC_SIM_IMAGE_NAME="nvcr.io/nvidia/isaac-sim"
ARG ISAAC_SIM_IMAGE_TAG="2023.1.1"

### Base image <https://hub.docker.com/_/ubuntu>
ARG BASE_IMAGE_NAME="ubuntu"
ARG BASE_IMAGE_TAG="jammy"

FROM ${ISAAC_SIM_IMAGE_NAME}:${ISAAC_SIM_IMAGE_TAG} AS isaac_sim
FROM ${BASE_IMAGE_NAME}:${BASE_IMAGE_TAG} AS base

### Use bash as the default shell
SHELL ["/bin/bash", "-o", "pipefail", "-c"]

### Create a barebones entrypoint that is conditionally updated throughout the Dockerfile
RUN echo "#!/usr/bin/env bash" >> /entrypoint.bash && \
    chmod +x /entrypoint.bash

### Select the preferred C/C++ compiler
## TODO: Benchmark clang vs gcc
# ARG CC="clang"
# ARG CXX="clang++"
# RUN echo -e "\n# Preferred C/C++ compiler" >> /entrypoint.bash && \
#     echo "export CC=\"${CC}\"" >> /entrypoint.bash && \
#     echo "export CXX=\"${CXX}\"" >> /entrypoint.bash

# ### Install or build Python
# #   Note: The runtime performance of the built Python is a bit better in most aspects of the pyperformance benchmark
# #         However, ROS/Gazebo installation seems to overwrite the built Python with the system Python
# ARG BUILD_PYTHON=false
# ARG PYTHON_VERSION="3.10.13"
# RUN if [[ "${BUILD_PYTHON,,}" = true ]]; then \
#     PYTHON_DL_PATH="/tmp/Python-${PYTHON_VERSION}.tar.xz" && \
#     PYTHON_SRC_DIR="/tmp/python${PYTHON_VERSION}" && \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
#     libdb4o-cil-dev \
#     libgdm-dev \
#     libncurses5-dev \
#     libpcap-dev \
#     libreadline-dev \
#     libsqlite3-dev \
#     libtk8.6 && \
#     rm -rf /var/lib/apt/lists/* && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://www.python.org/ftp/python/${PYTHON_VERSION}/Python-${PYTHON_VERSION}.tar.xz" -o "${PYTHON_DL_PATH}" && \
#     mkdir -p "${PYTHON_SRC_DIR}" && \
#     tar xf "${PYTHON_DL_PATH}" -C "${PYTHON_SRC_DIR}" --strip-components=1 && \
#     rm "${PYTHON_DL_PATH}" && \
#     cd "${PYTHON_SRC_DIR}" && \
#     "${PYTHON_SRC_DIR}/configure" --enable-shared --enable-optimizations --with-lto --prefix="/usr/local" && \
#     make -j "$(nproc)" && \
#     make install && \
#     cd - && \
#     rm -rf "${PYTHON_SRC_DIR}" && \
#     ln -sf "/usr/local/bin/python${PYTHON_VERSION%%.*}" /usr/local/bin/python && \
#     ln -sf "/usr/local/bin/pip${PYTHON_VERSION%%.*}" /usr/local/bin/pip ; \
#     else \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
#     "python${PYTHON_VERSION%.*}" \
#     "python${PYTHON_VERSION%.*}-dev" \
#     "python${PYTHON_VERSION%%.*}-pip" && \
#     rm -rf /var/lib/apt/lists/* && \
#     ln -sf "/usr/bin/python${PYTHON_VERSION%%.*}" /usr/bin/python && \
#     ln -sf "/usr/bin/pip${PYTHON_VERSION%%.*}" /usr/bin/pip ; \
#     fi

### Build OpenUSD
ARG OPENUSD_VERSION="22.11"
COPY ./.docker/internal/pxr_sys/patches/src/build_scripts/build_usd.py.patch /tmp/build_usd.py.patch
# hadolint ignore=SC2016
RUN OPENUSD_DL_PATH="/tmp/OpenUSD-${OPENUSD_VERSION}.tar.gz" && \
    OPENUSD_SRC_DIR="/tmp/OpenUSD-${OPENUSD_VERSION}" && \
    OPENUSD_INSTALL_DIR="${HOME}/openusd" && \
    echo -e "\n# OpenUSD ${OPENUSD_VERSION}" >> /entrypoint.bash && \
    echo "export OPENUSD_PATH=\"${OPENUSD_INSTALL_DIR}\"" >> /entrypoint.bash && \
    echo '# export PATH="${OPENUSD_PATH}/bin${PATH:+:${PATH}}"' >> /entrypoint.bash && \
    echo '# export LD_LIBRARY_PATH="${OPENUSD_PATH}/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"' >> /entrypoint.bash && \
    echo '# export PYTHONPATH="${OPENUSD_PATH}/lib/python${PYTHONPATH:+:${PYTHONPATH}}"' >> /entrypoint.bash && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    build-essential \
    ca-certificates \
    clang \
    cmake \
    curl \
    libarchive-dev \
    libgl-dev \
    libglfw3-dev \
    libglib2.0-dev \
    libglu-dev \
    libglu1-mesa-dev \
    libilmbase-dev \
    libssl-dev \
    libtbb2-dev \
    libx11-dev \
    libxt-dev \
    pkg-config \
    python3-dev \
    python3-pip && \
    rm -rf /var/lib/apt/lists/* && \
    python3 -m pip install --no-cache-dir PyOpenGL==3.1.7 pyside6==6.6.0 && \
    curl --proto "=https" --tlsv1.2 -sSfL "https://github.com/PixarAnimationStudios/OpenUSD/archive/refs/tags/v${OPENUSD_VERSION}.tar.gz" -o "${OPENUSD_DL_PATH}" && \
    mkdir -p "${OPENUSD_SRC_DIR}" && \
    tar xf "${OPENUSD_DL_PATH}" -C "${OPENUSD_SRC_DIR}" --strip-components=1 && \
    rm "${OPENUSD_DL_PATH}" && \
    if [[ "${OPENUSD_VERSION}" = "22.11" ]]; then \
    patch --unified --strip=1 --batch --follow-symlinks --ignore-whitespace --input=/tmp/build_usd.py.patch --directory="${OPENUSD_SRC_DIR}" ; \
    fi && \
    rm /tmp/build_usd.py.patch && \
    python3 "${OPENUSD_SRC_DIR}/build_scripts/build_usd.py" \
    --build-shared \
    --build-variant=release --prefer-speed-over-safety \
    --use-cxx11-abi=0 \
    --build-args USD,"-DPXR_LIB_PREFIX=lib" \
    --no-tests --no-examples --no-tutorials --no-tools --no-docs \
    --usdview \
    --python --no-debug-python \
    --usd-imaging \
    --no-ptex \
    --openvdb \
    --no-embree \
    --no-prman \
    --no-openimageio \
    --no-opencolorio \
    --alembic \
    --no-hdf5 \
    --draco \
    --materialx \
    "${OPENUSD_INSTALL_DIR}" && \
    rm -rf "${OPENUSD_SRC_DIR}" "${OPENUSD_INSTALL_DIR}/src"

### Copy Isaac Sim into the base image
ARG ISAAC_SIM_PATH="/root/isaac_sim"
ARG CARB_APP_PATH="${ISAAC_SIM_PATH}/kit"
ENV ISAAC_SIM_PYTHON_EXE="${ISAAC_SIM_PATH}/python.sh"
COPY --from=isaac_sim /isaac-sim "${ISAAC_SIM_PATH}"
COPY --from=isaac_sim /root/.nvidia-omniverse/config /root/.nvidia-omniverse/config
COPY --from=isaac_sim /etc/vulkan/icd.d/nvidia_icd.json /etc/vulkan/icd.d/nvidia_icd.json
RUN ISAAC_SIM_VERSION="$(cut -d'-' -f1 < "${ISAAC_SIM_PATH}/VERSION")" && \
    echo -e "\n# Isaac Sim ${ISAAC_SIM_VERSION}" >> /entrypoint.bash && \
    echo "export ISAAC_SIM_VERSION=\"${ISAAC_SIM_VERSION}\"" >> /entrypoint.bash && \
    echo "export ISAAC_SIM_PATH=\"${ISAAC_SIM_PATH}\"" >> /entrypoint.bash && \
    echo "export ISAACSIM_PATH=\"${ISAAC_SIM_PATH}\"" >> /entrypoint.bash && \
    echo "export ISAAC_SIM_PYTHON_EXE=\"${ISAAC_SIM_PYTHON_EXE}\"" >> /entrypoint.bash && \
    echo "export ISAACSIM_PYTHON_EXE=\"${ISAAC_SIM_PYTHON_EXE}\"" >> /entrypoint.bash && \
    echo "export CARB_APP_PATH=\"${CARB_APP_PATH}\"" >> /entrypoint.bash && \
    echo "export OMNI_SERVER=\"http://omniverse-content-production.s3-us-west-2.amazonaws.com/Assets/Isaac/${ISAAC_SIM_VERSION}\"" >> /entrypoint.bash && \
    echo "export OMNI_KIT_ALLOW_ROOT=\"1\"" >> /entrypoint.bash && \
    echo "# source \"${CARB_APP_PATH}/setup_python_env.sh\" --" >> /entrypoint.bash && \
    echo "# source \"${ISAAC_SIM_PATH}/setup_python_env.sh\" --" >> /entrypoint.bash

### Redownload Carbonite
#   Reason: Isaac Sim 2023.1.X Docker image seems to have some issues with symbolic links (or something) and it causes problems with linking OpenUSD libraries
ARG CARB_APP_REDOWNLOAD=true
ARG CARB_APP_REDOWNLOAD_VERSION="105.1.2"
ARG CARB_APP_REDOWNLOAD_BUILD_HASH="release.133510.b82c1e1e"
ARG CARB_APP_REDOWNLOAD_URL="https://d4i3qtqj3r0z5.cloudfront.net/kit-sdk%40${CARB_APP_REDOWNLOAD_VERSION}%2B${CARB_APP_REDOWNLOAD_BUILD_HASH}.tc.linux-x86_64.release.7z"
RUN if [[ "${CARB_APP_REDOWNLOAD,,}" = true ]]; then \
    echo -e "\n# Carb app ${CARB_APP_REDOWNLOAD_VERSION}" >> /entrypoint.bash && \
    echo "export CARB_APP_PATH=\"${CARB_APP_PATH}\"" >> /entrypoint.bash && \
    echo "# source \"${CARB_APP_PATH}/setup_python_env.sh\" --" >> /entrypoint.bash && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    ca-certificates \
    curl \
    p7zip-full && \
    rm -rf /var/lib/apt/lists/* && \
    rm -rf "${CARB_APP_PATH}" && \
    CARB_APP_DL_PATH="/tmp/kit-sdk-${CARB_APP_REDOWNLOAD_VERSION}+${CARB_APP_REDOWNLOAD_BUILD_HASH}.tc.linux-x86_64.release.7z" && \
    curl --proto "=https" --tlsv1.2 -sSfL "${CARB_APP_REDOWNLOAD_URL}" -o "${CARB_APP_DL_PATH}" && \
    7z x "${CARB_APP_DL_PATH}" -o"${CARB_APP_PATH}" && \
    rm "${CARB_APP_DL_PATH}" ; \
    fi

### Install Orbit
ARG INSTALL_ORBIT=true
ARG INSTALL_ORBIT_HASH="e444df7d75094dfd1339e9bfea7e2ac24448c4f4"
ARG ORBIT_PATH="/root/isaac_sim_orbit"
# hadolint ignore=SC2044
RUN if [[ "${INSTALL_ORBIT,,}" = true ]]; then \
    echo -e "\n# Orbit ${INSTALL_ORBIT_HASH}" >> /entrypoint.bash && \
    echo "export ORBIT_PATH=\"${ORBIT_PATH}\"" >> /entrypoint.bash && \
    apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    build-essential \
    cmake \
    git && \
    rm -rf /var/lib/apt/lists/* && \
    git clone https://github.com/NVIDIA-Omniverse/orbit.git "${ORBIT_PATH}" && \
    git -C "${ORBIT_PATH}" reset --hard "${INSTALL_ORBIT_HASH}" && \
    for extension in $(find -L "${ORBIT_PATH}/source/extensions" -mindepth 1 -maxdepth 1 -type d); do \
    if [ -f "${extension}/setup.py" ]; then \
    ${ISAAC_SIM_PYTHON_EXE} -m pip install --editable "${extension}" ; \
    fi ; \
    done && \
    ${ISAAC_SIM_PYTHON_EXE} -m pip install --editable "${ORBIT_PATH}/source/extensions/omni.isaac.orbit_tasks[all]" ; \
    fi

### Install dependencies
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    build-essential \
    clang \
    cmake \
    git \
    libarchive-dev \
    libgl-dev \
    libglu-dev \
    libilmbase-dev \
    libssl-dev \
    libx11-dev \
    libxt-dev \
    nvidia-cuda-dev \
    pkg-config \
    pybind11-dev \
    python3-dev && \
    rm -rf /var/lib/apt/lists/*

### (Optional) Install Blender Python module
ARG INSTALL_BPY=true
ARG BPY_VERSION="3.6.0"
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

# ### (Optional) Build Blender Python module
# ARG BUILD_BPY=true
# ARG BUILD_BPY_VERSION="3.6.5"
# RUN if [[ "${BUILD_BPY,,}" = true ]]; then \
#     BPY_DL_PATH="/tmp/blender_src-${BUILD_BPY_VERSION}.tar.gz" && \
#     BPY_SRC_DIR="/tmp/blender_src-${BUILD_BPY_VERSION}" && \
#     BPY_INSTALL_DIR="${HOME}/bpy" && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://projects.blender.org/blender/blender/archive/v${BUILD_BPY_VERSION}.tar.gz" -o "${BPY_DL_PATH}" && \
#     mkdir -p "${BPY_SRC_DIR}/blender" && \
#     tar xf "${BPY_DL_PATH}" -C "${BPY_SRC_DIR}/blender" --strip-components=1 && \
#     rm "${BPY_DL_PATH}" && \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
#     libdbus-1-dev \
#     libegl-dev \
#     libwayland-dev \
#     libx11-dev \
#     libxcursor-dev \
#     libxi-dev \
#     libxinerama-dev \
#     libxkbcommon-dev \
#     libxrandr-dev \
#     libxxf86vm-dev \
#     linux-libc-dev \
#     subversion \
#     wayland-protocols && \
#     rm -rf /var/lib/apt/lists/* && \
#     mkdir -p "${BPY_SRC_DIR}/lib" && \
#     svn checkout https://svn.blender.org/svnroot/bf-blender/trunk/lib/linux_x86_64_glibc_228 "${BPY_SRC_DIR}/lib/linux_x86_64_glibc_228" && \
#     mkdir -p "${BPY_INSTALL_DIR}" && \
#     cmake -S "${BPY_SRC_DIR}/blender" -B "${BPY_INSTALL_DIR}" -C "${BPY_SRC_DIR}/blender/build_files/cmake/config/bpy_module.cmake" -DWITH_CODEC_AVI=OFF -DWITH_CODEC_FFMPEG=OFF -DWITH_CODEC_SNDFILE=OFF -DWITH_OPENVDB=OFF -DWITH_OPENVDB_BLOSC=OFF -DWITH_USD=OFF && \
#     make -C "${BPY_INSTALL_DIR}" -j "$(nproc)" && \
#     make -C "${BPY_INSTALL_DIR}" install && \
#     rm -rf "${BPY_SRC_DIR}" "${BPY_INSTALL_DIR}/source" && \
#     echo -e "\n# Blender" >> /entrypoint.bash && \
#     echo '# export PYTHONPATH="${BPY_INSTALL_DIR}/bin${PYTHONPATH:+:${PYTHONPATH}}"' >> /entrypoint.bash ; \
#     fi

# ### (Optional) Install Blender application
# ARG INSTALL_BLENDER=true
# ARG BLENDER_VERSION="${BPY_VERSION}"
# # hadolint ignore=SC2016
# RUN if [[ "${INSTALL_BLENDER,,}" = true ]]; then \
#     BLENDER_DL_PATH="/tmp/blender-${BLENDER_VERSION}.tar.xz" && \
#     BLENDER_INSTALL_DIR="${HOME}/blender" && \
#     echo -e "\n# Blender ${BLENDER_VERSION}" >> /entrypoint.bash && \
#     echo "export BLENDER_PATH=\"${BLENDER_INSTALL_DIR}\"" >> /entrypoint.bash && \
#     echo 'export PATH="${BLENDER_PATH}${PATH:+:${PATH}}"' >> /entrypoint.bash && \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
#     libdbus-1-dev \
#     libsm6 \
#     libxcursor-dev \
#     libxi-dev \
#     libxinerama-dev \
#     libxkbcommon-dev \
#     libxrandr-dev \
#     libxxf86vm-dev && \
#     rm -rf /var/lib/apt/lists/* && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://download.blender.org/release/Blender${BLENDER_VERSION%.*}/blender-${BLENDER_VERSION}-linux-x64.tar.xz" -o "${BLENDER_DL_PATH}" && \
#     mkdir -p "${BLENDER_INSTALL_DIR}" && \
#     tar xf "${BLENDER_DL_PATH}" -C "${BLENDER_INSTALL_DIR}" --strip-components=1 && \
#     rm "${BLENDER_DL_PATH}" ; \
#     fi

# ### (Optional) Install MuJoCo
# ARG INSTALL_MUJOCO=true
# ARG MUJOCO_VERSION="3.0.0"
# # hadolint ignore=SC2016
# RUN if [[ "${INSTALL_MUJOCO,,}" = true ]]; then \
#     MUJOCO_DL_PATH="/tmp/mujoco-${MUJOCO_VERSION}.tar.xz" && \
#     MUJOCO_INSTALL_DIR="${HOME}/mujoco" && \
#     echo -e "\n# MuJoCo ${MUJOCO_VERSION}" >> /entrypoint.bash && \
#     echo "export MUJOCO_PATH=\"${MUJOCO_INSTALL_DIR}\"" >> /entrypoint.bash && \
#     echo '# export PATH="${MUJOCO_PATH}/bin${PATH:+:${PATH}}"' >> /entrypoint.bash && \
#     echo '# export LD_LIBRARY_PATH="${MUJOCO_PATH}/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"' >> /entrypoint.bash && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://github.com/google-deepmind/mujoco/releases/download/${MUJOCO_VERSION}/mujoco-${MUJOCO_VERSION}-linux-x86_64.tar.gz" -o "${MUJOCO_DL_PATH}" && \
#     mkdir -p "${MUJOCO_INSTALL_DIR}" && \
#     tar xf "${MUJOCO_DL_PATH}" -C "${MUJOCO_INSTALL_DIR}" --strip-components=1 && \
#     rm "${MUJOCO_DL_PATH}" ; \
#     fi

# ### (Optional) Install or build Gazebo
# ARG INSTALL_GZ=true
# ARG BUILD_GZ=false
# ARG GZ_VERSION="harmonic"
# RUN if [[ "${INSTALL_GZ,,}" = true ]]; then \
#     echo -e "\n# Gazebo ${GZ_VERSION^}" >> /entrypoint.bash && \
#     echo "export GZ_VERSION=\"${GZ_VERSION}\"" >> /entrypoint.bash && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://packages.osrfoundation.org/gazebo.gpg" -o /usr/share/keyrings/pkgs-osrf-archive-keyring.gpg && \
#     echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/pkgs-osrf-archive-keyring.gpg] http://packages.osrfoundation.org/gazebo/ubuntu-stable $(source /etc/os-release && echo "${UBUNTU_CODENAME}") main" > /etc/apt/sources.list.d/gazebo-stable.list && \
#     if [[ "${BUILD_GZ,,}" = true ]]; then \
#     GZ_DIR="${HOME}/gz" && \
#     GZ_SRC_DIR="${GZ_DIR}/src" && \
#     GZ_INSTALL_DIR="${GZ_DIR}/install" && \
#     GZ_LOG_DIR="${GZ_DIR}/log" && \
#     mkdir -p "${GZ_SRC_DIR}" && \
#     python3 -m pip install --no-cache-dir setuptools==59.8.0 && \
#     python3 -m pip install --no-cache-dir argcomplete==3.1.2 colcon-common-extensions==0.3.0 vcstool==0.3.0 && \
#     vcs import --shallow --input "https://raw.githubusercontent.com/gazebo-tooling/gazebodistro/master/collection-${GZ_VERSION}.yaml" "${GZ_SRC_DIR}" && \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends $(sort -u $(find "${GZ_SRC_DIR}" -iname "packages-$(source /etc/os-release && echo "${UBUNTU_CODENAME}").apt" -o -iname "packages.apt" | grep -v "/\.git/") | sed "/gz\|sdf/d" | tr "\n" " ") && \
#     rm -rf /var/lib/apt/lists/* && \
#     cd "${GZ_DIR}" && \
#     colcon build --merge-install --symlink-install --cmake-args "-DCMAKE_BUILD_TYPE=Release" "-DBUILD_TESTING=OFF" && \
#     cd - && \
#     rm -rf "${GZ_LOG_DIR}" && \
#     echo "source \"${GZ_INSTALL_DIR}/setup.bash\" --" >> /entrypoint.bash ; \
#     else \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends "gz-${GZ_VERSION}" && \
#     rm -rf /var/lib/apt/lists/* ; \
#     fi ; \
#     fi

# ### (Optional) Install or build ROS
# ARG INSTALL_ROS=true
# ARG BUILD_ROS=false
# ARG ROS_DISTRO="humble"
# RUN if [[ "${INSTALL_ROS,,}" = true ]]; then \
#     echo -e "\n# ROS ${ROS_DISTRO^}" >> /entrypoint.bash && \
#     curl --proto "=https" --tlsv1.2 -sSfL "https://raw.githubusercontent.com/ros/rosdistro/master/ros.key" -o /usr/share/keyrings/ros-archive-keyring.gpg && \
#     echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/ros-archive-keyring.gpg] http://packages.ros.org/ros2/ubuntu $(source /etc/os-release && echo "${UBUNTU_CODENAME}") main" > /etc/apt/sources.list.d/ros2.list && \
#     if [[ "${BUILD_ROS,,}" = true ]]; then \
#     ROS_DIR="${HOME}/ros" && \
#     ROS_SRC_DIR="${ROS_DIR}/src" && \
#     ROS_INSTALL_DIR="${ROS_DIR}/install" && \
#     ROS_LOG_DIR="${ROS_DIR}/log" && \
#     mkdir -p "${ROS_SRC_DIR}" && \
#     python3 -m pip install --no-cache-dir setuptools==59.8.0 && \
#     python3 -m pip install --no-cache-dir argcomplete==3.1.2 colcon-common-extensions==0.3.0 vcstool==0.3.0 rosdep==0.22.2 && \
#     vcs import --shallow --input "https://raw.githubusercontent.com/ros2/ros2/${ROS_DISTRO}/ros2.repos" "${ROS_SRC_DIR}" ; \
#     rosdep init && \
#     apt-get update && \
#     rosdep update --rosdistro="${ROS_DISTRO}" && \
#     DEBIAN_FRONTEND=noninteractive rosdep install -y -r -i --rosdistro "${ROS_DISTRO}" --from-paths "${ROS_SRC_DIR}" --skip-keys "fastcdr rti-connext-dds-6.0.1 urdfdom_headers" && \
#     rm -rf /var/lib/apt/lists/* && \
#     cd "${ROS_DIR}" && \
#     colcon build --merge-install --symlink-install --cmake-args "-DCMAKE_BUILD_TYPE=Release" "-DBUILD_TESTING=OFF" && \
#     cd - && \
#     rm -rf "${ROS_LOG_DIR}" && \
#     echo "# source \"${ROS_INSTALL_DIR}/setup.bash\" --" >> /entrypoint.bash ; \
#     else \
#     apt-get update && \
#     DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
#     "ros-${ROS_DISTRO}-desktop" \
#     "ros-${ROS_DISTRO}-vision-msgs" && \
#     rm -rf /var/lib/apt/lists/* && \
#     echo "# source \"/opt/ros/${ROS_DISTRO}/setup.bash\" --" >> /entrypoint.bash ; \
#     fi ; \
#     fi

### Install Rust
ARG RUST_VERSION="1.75"
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    ca-certificates \
    curl \
    mold && \
    rm -rf /var/lib/apt/lists/* && \
    curl --proto "=https" --tlsv1.2 -sSfL "https://sh.rustup.rs" | sh -s -- --no-modify-path -y --default-toolchain "${RUST_VERSION}" --profile default && \
    echo -e "\n# Rust ${RUST_VERSION}" >> /entrypoint.bash && \
    echo "source \"${HOME}/.cargo/env\" --" >> /entrypoint.bash && \
    echo "export CARGO_TARGET_DIR=\"${HOME}/ws_target\"" >> /entrypoint.bash && \
    echo "export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=\"-Clink-arg=-fuse-ld=mold -Ctarget-cpu=native\"" >> /entrypoint.bash

### Use Python embedded inside Isaac Sim
RUN echo "export PYO3_PYTHON=\"${ISAAC_SIM_PYTHON_EXE}\"" >> /entrypoint.bash

### Finalize the entrypoint and source it in the ~/.bashrc
# hadolint ignore=SC2016
RUN echo -e "\n# Execute the command" >> /entrypoint.bash && \
    echo -en 'exec "${@}"\n' >> /entrypoint.bash && \
    echo -e "\n# Source the entrypoint" >> "${HOME}/.bashrc" && \
    echo -en "source /entrypoint.bash --\n" >> "${HOME}/.bashrc"
ENTRYPOINT ["/entrypoint.bash"]

### Configure the workspace
ARG WORKSPACE="/root/ws"
ENV WORKSPACE="${WORKSPACE}"
WORKDIR ${WORKSPACE}

ARG VERSION="0.2.0"

# ### Install RL dependencies
# # NOTE: gymnasium is installed both for Isaac and system. Isaac is used during runtime and system installation is used while building gymnasium_sys
RUN $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir setuptools==65.5.0 && \
    # $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir bpy=="$BPY_VERSION" && \
    # $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir gymnasium==0.29.1 && \
    # $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir stable-baselines3[extra]==2.2.1 sb3-contrib==2.2.1 && \
    $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir git+https://github.com/AndrejOrsula/dreamerv3.git@no_replay_saver && \
    $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir --upgrade "jax[cuda11_pip]" -f https://storage.googleapis.com/jax-releases/jax_cuda_releases.html
# $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir --upgrade "jax[cuda12_pip]" -f https://storage.googleapis.com/jax-releases/jax_cuda_releases.html
# $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir typing_extensions==4.3.0


# RUN $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir git+https://github.com/AndrejOrsula/dreamerv3.git && \
#     $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir --upgrade "jax[cuda12_pip]" -f https://storage.googleapis.com/jax-releases/jax_cuda_releases.html

# # This should not be necessary, but ...
# RUN pip install --no-cache-dir setuptools==65.5.0 && \
#     pip install --no-cache-dir bpy=="$BPY_VERSION" && \
#     pip install --no-cache-dir gymnasium==0.29.1 && \
#     pip install --no-cache-dir stable-baselines3[extra]==2.2.1 sb3-contrib==2.2.1 && \
#     pip install --no-cache-dir git+https://github.com/AndrejOrsula/dreamerv3.git && \
#     pip install --no-cache-dir --upgrade "jax[cuda12_pip]" -f https://storage.googleapis.com/jax-releases/jax_cuda_releases.html

### Copy the source
COPY . "${WORKSPACE}"

RUN ${ISAAC_SIM_PYTHON_EXE} -m pip install --editable "${WORKSPACE}/omni.isaac.assembly_tasks"

# ### Build the project
# RUN source /entrypoint.bash -- && \
#     cargo build --release --all-targets

# RUN source /entrypoint.bash -- && \
#     cargo build --release --bin peg_in_hole_dreamerv3 && \
#     cargo build --release --bin peg_in_hole_ppo && \
#     cargo build --release --bin peg_in_hole_sac

RUN $ISAAC_SIM_PYTHON_EXE -m pip uninstall -y typing_extensions
RUN $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir typing_extensions==4.10.0

# for singularity usage, have to create the directories that will binded
RUN mkdir -p ${ISAAC_SIM_PATH}/kit/cache && \
    mkdir -p root/.cache/ov && \
    mkdir -p root/.cache/pip && \
    mkdir -p root/.cache/nvidia/GLCache &&  \
    mkdir -p root/.nv/ComputeCache && \
    mkdir -p root/.nvidia-omniverse/logs && \
    mkdir -p root/.local/share/ov/data && \
    mkdir -p root/Documents

RUN echo "alias python=${ISAAC_SIM_PYTHON_EXE}" >> "${HOME}/.bashrc" && \
    echo "alias python3=${ISAAC_SIM_PYTHON_EXE}" >> "${HOME}/.bashrc" && \
    echo "alias pip='${ISAAC_SIM_PYTHON_EXE} -m pip'" >> "${HOME}/.bashrc" && \
    echo "alias pip3='${ISAAC_SIM_PYTHON_EXE} -m pip'" >> "${HOME}/.bashrc" && \
    echo "alias tensorboard='${ISAAC_SIM_PYTHON_EXE} ${ISAAC_SIM_PATH}/tensorboard'" >> "${HOME}/.bashrc"

COPY omni.isaac.assembly_tasks/omni/isaac/assembly_tasks/apps/omni.isaac.sim.python.gym.camera.kit /root/isaac_sim/apps/omni.isaac.sim.python.gym.camera.kit

RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends \
    ffmpeg && \
    rm -rf /var/lib/apt/lists/*

RUN $ISAAC_SIM_PYTHON_EXE -m pip install --no-cache-dir matplotlib

WORKDIR "${WORKSPACE}/omni.isaac.assembly_tasks/scripts"

### Set the default command
CMD ["bash"]
