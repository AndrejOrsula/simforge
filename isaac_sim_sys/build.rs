use std::env;
use std::path::PathBuf;

const ISAAC_SIM_ROOT: &str = "/root/isaac_sim";

fn main() -> miette::Result<()> {
    let mut include_paths = vec![format!("{}/kit/dev/include", ISAAC_SIM_ROOT)];
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/materialx/libraries/stdlib/genosl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/tests/ctest/testUsdMtlxFileFormat/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/fusion/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/spirit/repository/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_release-kit-release-integ-23-04-105-0-0/include/boost/spirit/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/materialx/libraries/stdlib/genosl/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/tests/ctest/testUsdMtlxFileFormat/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/fusion/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/spirit/repository/include".to_string());
    include_paths.push("/root/.cache/packman/chk/nv-usd/22.11.nv.0.2.1060.196d6f2d-linux64_py310-centos_debug-kit-release-integ-23-04-105-0-0/include/boost/spirit/include".to_string());
    include_paths
        .push("/root/.cache/packman/chk/python/3.10.10+nv1-linux-x86_64/include".to_string());
    include_paths.push("/root/.cache/packman/chk/pybind11/2.7.1-0/include".to_string());
    include_paths.push("/root/.cache/packman/chk/doctest/2.4.5-1/include".to_string());
    include_paths
        .push("/root/.cache/packman/chk/repo_docs/0.34.0/omni/repo/docs/include".to_string());
    // include_paths.push("/root/.cache/packman/chk/carb_sdk+plugins.linux-x86_64/146.11+release146.tc8764.2c00bbae/include".to_string());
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

    let mut b = autocxx_build::Builder::new("src/lib.rs", include_paths.clone())
        .extra_clang_args(&["-std=c++17"])
        .build()?;
    b.flag_if_supported("-std=c++17").compile("isaacsim-demo");

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let path_args: Vec<String> = include_paths
        .iter()
        .map(|path| format!("-I{}", path))
        .collect();
    let bindings = bindgen::Builder::default()
        // The input header we would like to generate bindings for.
        .header("wrapper.h")
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .allowlist_type("carb.*::PluginLoadingDesc")
        // .allowlist_type("carb.*::Framework")
        .clang_args(path_args)
        // Tell cargo to invalidate the built crate whenever any of the included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .unwrap();

    // Write the bindings to the $OUT_DIR/bindgen.rs file.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindgen.rs"))
        .expect("Couldn't write bindings!");

    println!("cargo:rerun-if-changed=src/lib.rs");
    // Add instructions to link to any C++ libraries you need.

    // // Tell cargo to look for shared libraries in the specified directory
    // println!("cargo:rustc-link-search={ISAAC_SIM_ROOT}");
    // // Tell cargo to tell rustc to link the system omni
    // // shared library.
    // println!("cargo:rustc-link-lib=omni");

    Ok(())
}
