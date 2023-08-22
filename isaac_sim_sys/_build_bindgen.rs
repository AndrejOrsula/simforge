use std::env;
use std::path::PathBuf;

const ISAAC_SIM_ROOT: &str = "/root/isaac_sim";

// /root/isaac_sim/kit/extscore/omni.syntheticdata/include
// /root/isaac_sim/kit/extscore/omni.kit.pip_archive/pip_prebundle/numpy/core/include
// /root/isaac_sim/kit/extscore/usdrt.scenegraph/include
// /root/isaac_sim/kit/extscore/omni.mtlx/libraries/stdlib/genosl/include
// /root/isaac_sim/kit/extscore/omni.usd.libs/materialx/libraries/stdlib/genosl/include
// /root/isaac_sim/kit/python/include
// /root/isaac_sim/kit/dev/ogn/include
// /root/isaac_sim/kit/dev/fabric/include
// /root/isaac_sim/kit/dev/gsl/include
// /root/isaac_sim/kit/dev/include

fn main() {
    // Tell cargo to look for shared libraries in the specified directory
    println!("cargo:rustc-link-search={ISAAC_SIM_ROOT}");

    // Tell cargo to tell rustc to link the system omni
    // shared library.
    println!("cargo:rustc-link-lib=omni");

    // Tell cargo to invalidate the built crate whenever the wrapper changes
    println!("cargo:rerun-if-changed=wrapper.h");

    let mut include_paths = vec![format!("{}/kit/dev/include", ISAAC_SIM_ROOT)];
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/materialx/libraries/stdlib/genosl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/share/usd/examples/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/tests/ctest/testUsdMtlxFileFormat/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/fusion/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/spirit/repository/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/spirit/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/materialx/libraries/stdlib/genosl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/share/usd/examples/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/tests/ctest/testUsdMtlxFileFormat/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/fusion/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/spirit/repository/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/spirit/include".to_string());
    include_paths.push(
        "/root/.cache/packman/chk/imgui/1.77_WIP-277297b1/examples/libs/glfw/include".to_string(),
    );
    include_paths
        .push("/root/.cache/packman/chk/python/3.10.10+nv1-linux-x86_64/include".to_string());
    include_paths.push("/root/.cache/packman/chk/pybind11/2.7.1-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/doctest/2.4.5-1/include".to_string());
    include_paths
        .push("/root/.cache/packman/chk/repo_docs/0.34.0/omni/repo/docs/include".to_string());
    include_paths.push("/root/.cache/packman/chk/carb_sdk+plugins.linux-x86_64/146.11+release146.tc8764.2c00bbae/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/python/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/dev/ogn/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/dev/fabric/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/dev/gsl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/dev/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/omni.syntheticdata/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/omni.kit.pip_archive/pip_prebundle/numpy/core/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/omni.kit.scene_view.usd/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/usdrt.scenegraph/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/omni.mtlx/libraries/stdlib/genosl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/kit-sdk/105.0.2+release.109459.e3a297f7.tc.linux-x86_64.release/exts/omni.usd.libs/materialx/libraries/stdlib/genosl/include".to_string());

    include_paths.push("/usr/include/c++/11/".to_string());

    let path_args: Vec<String> = include_paths
        .iter()
        .map(|path| format!("-I{}", path))
        .collect();

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let bindings = bindgen::Builder::default()
        // The input header we would like to generate
        // bindings for.
        .header("wrapper.h")
        .clang_arg("-x")
        .clang_arg("C++")
        .clang_args(path_args)
        // .clang_arg("-stdc++11")
        // Tell cargo to invalidate the built crate whenever any of the
        .allowlist_type("IApp")
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        // Finish the builder and generate the bindings.
        .generate()
        // Unwrap the Result and panic on failure.
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
