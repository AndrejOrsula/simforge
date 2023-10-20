/// List of libraries to link against (`-l`)
#[cfg(all(feature = "monolithic_lib", not(feature = "link_python")))]
const LINK_LIBS: [&str; 2] = ["tbb", "usd_ms"];
#[cfg(all(feature = "monolithic_lib", feature = "link_python"))]
const LINK_LIBS: [&str; 3] = ["boost_python310", "tbb", "usd_ms"];
#[cfg(all(not(feature = "monolithic_lib"), not(feature = "link_python")))]
const LINK_LIBS: [&str; 53] = [
    "ar",
    "arch",
    "cameraUtil",
    "garch",
    "geomUtil",
    "gf",
    "glf",
    "hd",
    "hdGp",
    "hdsi",
    "hdSt",
    "hdx",
    "hf",
    "hgi",
    "hgiGL",
    "hgiInterop",
    "hio",
    "js",
    "kind",
    "ndr",
    "osdCPU",
    "osdGPU",
    "pcp",
    "plug",
    "pxOsd",
    "sdf",
    "sdr",
    "tbb",
    "tf",
    "trace",
    "usd",
    "usdAppUtils",
    "usdGeom",
    "usdHydra",
    "usdImaging",
    "usdImagingGL",
    "usdLux",
    "usdMedia",
    "usdPhysics",
    "usdProc",
    "usdProcImaging",
    "usdRender",
    "usdRi",
    "usdRiImaging",
    "usdShade",
    "usdSkel",
    "usdSkelImaging",
    "usdUI",
    "usdUtils",
    "usdVol",
    "usdVolImaging",
    "vt",
    "work",
];
#[cfg(all(not(feature = "monolithic_lib"), feature = "link_python"))]
const LINK_LIBS: [&str; 54] = [
    "ar",
    "arch",
    "boost_python310",
    "cameraUtil",
    "garch",
    "geomUtil",
    "gf",
    "glf",
    "hd",
    "hdGp",
    "hdsi",
    "hdSt",
    "hdx",
    "hf",
    "hgi",
    "hgiGL",
    "hgiInterop",
    "hio",
    "js",
    "kind",
    "ndr",
    "osdCPU",
    "osdGPU",
    "pcp",
    "plug",
    "pxOsd",
    "sdf",
    "sdr",
    "tbb",
    "tf",
    "trace",
    "usd",
    "usdAppUtils",
    "usdGeom",
    "usdHydra",
    "usdImaging",
    "usdImagingGL",
    "usdLux",
    "usdMedia",
    "usdPhysics",
    "usdProc",
    "usdProcImaging",
    "usdRender",
    "usdRi",
    "usdRiImaging",
    "usdShade",
    "usdSkel",
    "usdSkelImaging",
    "usdUI",
    "usdUtils",
    "usdVol",
    "usdVolImaging",
    "vt",
    "work",
];

/// List of libraries that are not USD libraries (not prefixed with OPENUSD_LIB_PREFIX)
#[cfg(not(feature = "monolithic_lib"))]
const NON_USD_LINK_LIBS: [&str; 2] = ["boost_python310", "tbb"];

/// List of link paths (`-L`), either absolute or relative to the OPENUSD_PATH
const LINK_PATHS: [&str; 1] = ["lib"];

/// List of include paths (`-I`), either absolute or relative to the OPENUSD_PATH
#[cfg(not(feature = "link_python"))]
const INCLUDE_PATHS: [&str; 1] = ["include"];
#[cfg(feature = "link_python")]
// TODO: Find a better alternative for finding Python headers (e.g. could be vendored)
const INCLUDE_PATHS: [&str; 2] = ["include", "/usr/include/python3.10"];

/// Flag to enable C++11 ABI
#[cfg(not(feature = "use_cxx11_abi"))]
const USE_CXX11_ABI: &str = "0";
#[cfg(feature = "use_cxx11_abi")]
const USE_CXX11_ABI: &str = "1";

fn main() {
    // Configure rebuild triggers based on environment variables
    println!("cargo:rerun-if-env-changed=OPENUSD_PATH");

    // Locate OpenUSD (either from environment variable or vendored)
    let openusd_path = {
        if let Some(openusd_path) = std::env::var_os("OPENUSD_PATH") {
            let openusd_path = std::path::PathBuf::from(openusd_path);
            if !openusd_path.is_dir() {
                panic!(
                    "Environment variable `OPENUSD_PATH` does not point to a valid directory: `{}`",
                    openusd_path.display()
                );
            }
            openusd_path
        } else {
            // If the `vendored` feature is not enabled, panic and instruct the user
            #[cfg(not(feature = "vendored"))]
            panic!(
                "Unable to locate OpenUSD installation. Please, specify the `OPENUSD_PATH` \
                environment variable. If you wish to automatically download and compile it \
                during the build process, enable the `vendored` feature."
            );

            // If the `vendored` feature is enabled, download and compile OpenUSD (or use the previously cached installation)
            #[cfg(feature = "vendored")]
            vendored::download_and_compile_openusd().unwrap()
        }
    };
    // Verify that the OpenUSD installation contains the required subdirectories
    for path in LINK_PATHS {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() {
            continue;
        }
        let link_path = openusd_path.join(path);
        if !link_path.is_dir() {
            panic!(
                "The OpenUSD installation does not contain the required link path: `{}`",
                link_path.display()
            );
        }
    }
    for path in INCLUDE_PATHS {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() {
            continue;
        }
        let include_path = openusd_path.join(path);
        if !include_path.is_dir() {
            panic!(
                "The OpenUSD installation does not contain the required include path: `{}`",
                include_path.display()
            );
        }
    }

    // Configure link libraries
    #[cfg(feature = "monolithic_lib")]
    LINK_LIBS.into_iter().for_each(|lib| {
        println!("cargo:rustc-link-lib=dylib={lib}");
    });
    #[cfg(not(feature = "monolithic_lib"))]
    {
        // ENV: Determine the prefix of OpenUSD libraries when linking against them (analogous to the "-DPXR_LIB_PREFIX" build argument of OpenUSD)
        const DEFAULT_OPENUSD_LIB_PREFIX: &str = "lib";
        println!("cargo:rerun-if-env-changed=OPENUSD_LIB_PREFIX");
        let openusd_lib_prefix = std::env::var("OPENUSD_LIB_PREFIX")
            .unwrap_or_else(|_| DEFAULT_OPENUSD_LIB_PREFIX.to_string());
        let openusd_lib_prefix = openusd_lib_prefix.trim_start_matches("lib");

        LINK_LIBS.into_iter().for_each(|lib| {
            if NON_USD_LINK_LIBS.contains(&lib) {
                println!("cargo:rustc-link-lib=dylib={lib}");
            } else {
                println!("cargo:rustc-link-lib=dylib={openusd_lib_prefix}{lib}");
            }
        });
    }

    // Configure link paths
    let link_paths = LINK_PATHS
        .into_iter()
        .map(|path| {
            if std::path::PathBuf::from(path).is_relative() {
                format!("{}/{path}", openusd_path.display())
            } else {
                path.to_string()
            }
        })
        .collect::<Vec<_>>();
    link_paths.clone().into_iter().for_each(|path| {
        println!("cargo:rustc-link-search={path}");
    });

    // Create a symbolic link to the library in OUT_DIR to avoid manually setting the LD_LIBRARY_PATH during Cargo invocations
    // This is because Cargo automatically adds link search paths to the dynamic library search path only if for paths within OUT_DIR
    let openusd_path_out_dir_symlink =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
            .join("deps")
            .join("lib")
            .join(openusd_path.file_name().unwrap());
    built_different::create_symlink(&openusd_path, &openusd_path_out_dir_symlink).unwrap();
    LINK_PATHS.into_iter().for_each(|path| {
        let path = std::path::PathBuf::from(path);
        if path.is_relative() {
            println!(
                "cargo:rustc-link-search={}",
                openusd_path_out_dir_symlink.join(path).display()
            );
        }
    });

    // Apply patches to the headers in a duplicate `include_patched` directory
    built_different::apply_patches_in_duplicate_dir(
        "patches/include",
        openusd_path.join("include"),
        openusd_path.join("include_patched"),
    )
    .unwrap();

    // Configure includes (the order matters here, i.e. local and patched headers should be included first)
    let include_paths_openusd_local = ["./include".to_string()];
    let include_paths_openusd_patched = [format!("{}/include_patched", openusd_path.display())];
    let include_paths_openusd = INCLUDE_PATHS.into_iter().map(|path| {
        if std::path::PathBuf::from(path).is_relative() {
            format!("{}/{path}", openusd_path.display())
        } else {
            path.to_string()
        }
    });
    let include_paths = include_paths_openusd_local
        .into_iter()
        .chain(include_paths_openusd_patched)
        .chain(include_paths_openusd)
        .collect::<Vec<_>>();

    // Generate bindings with `autocxx`
    bindings::generate_autocxx(include_paths.clone()).unwrap();

    // Compile C++ code with `cpp`
    bindings::compile_cpp(include_paths, link_paths, LINK_LIBS).unwrap();
}

/// Module that contains functions for generating bindings.
mod bindings {
    pub fn generate_autocxx(
        include_paths: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
    ) -> anyhow::Result<()> {
        autocxx_build::Builder::new("src/ffi/bindings.rs", include_paths.into_iter())
            .extra_clang_args(&[
                "-x",
                "c++",
                "-std=c++17",
                "-stdlib=libstdc++",
                "-pthread",
                &format!("-D_GLIBCXX_USE_CXX11_ABI={}", super::USE_CXX11_ABI),
                "-Wno-everything",
            ])
            .build()?
            .compiler("clang")
            .flag("-x")
            .flag("c++")
            .flag("-std=c++17")
            .cpp_set_stdlib(Some("stdc++"))
            .flag("-pthread")
            .define("_GLIBCXX_USE_CXX11_ABI", Some(super::USE_CXX11_ABI))
            .flag("-Wno-everything")
            .compile("openusd_sys_autocxx");
        Ok(())
    }

    pub fn compile_cpp<'a>(
        include_paths: impl IntoIterator<Item = impl ToString>,
        link_paths: impl IntoIterator<Item = impl ToString>,
        link_libs: impl IntoIterator<Item = impl ToString> + Clone,
    ) -> anyhow::Result<()> {
        // Configure rebuild triggers based on file changes
        walkdir::WalkDir::new("src/ffi")
            .into_iter()
            .filter(|entry| {
                entry
                    .as_ref()
                    .map(|entry| {
                        entry.file_type().is_file()
                            && entry.path().extension() == Some("rs".as_ref())
                    })
                    .unwrap_or(false)
            })
            .for_each(|entry| {
                println!("cargo:rerun-if-changed={}", entry.unwrap().path().display());
            });

        let mut cpp_builder = cpp_build::Config::new();
        let mut cpp_builder = cpp_builder
            .compiler("clang")
            .flag("-x")
            .flag("c++")
            .flag("-std=c++17")
            .cpp_set_stdlib(Some("stdc++"))
            .define("_GLIBCXX_USE_CXX11_ABI", Some(super::USE_CXX11_ABI))
            .flag("-pthread")
            .flag("-Wno-everything");
        for path in include_paths.into_iter() {
            cpp_builder = cpp_builder.include(path.to_string());
        }
        for path in link_paths {
            for lib in link_libs.clone() {
                let object = std::path::Path::new(&path.to_string())
                    .join(format!("lib{}.so", lib.to_string()));
                if object.is_file() {
                    cpp_builder = cpp_builder.object(object);
                }
            }
        }
        cpp_builder.build("src/lib.rs");
        Ok(())
    }
}

#[cfg(feature = "vendored")]
mod vendored {
    pub fn download_and_compile_openusd() -> anyhow::Result<std::path::PathBuf> {
        // ENV: Determine if the download should be forced regardless of the cache validity
        println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_FORCE");
        let force_download = built_different::parse_bool_env("OPENUSD_DOWNLOAD_FORCE", false);

        // ENV: Determine the version of OpenUSD to download and compile
        const DEFAULT_OPENUSD_DOWNLOAD_VERSION: &str = "22.11";
        println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_VERSION");
        let openusd_version = std::env::var("OPENUSD_DOWNLOAD_VERSION")
            .unwrap_or_else(|_| DEFAULT_OPENUSD_DOWNLOAD_VERSION.to_string());

        // ENV: Determine the URL from which download OpenUSD source
        const DEFAULT_OPENUSD_DOWNLOAD_URL: &str =
        "https://github.com/PixarAnimationStudios/OpenUSD/archive/refs/tags/v${{VERSION}}.tar.gz";
        println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_URL");
        let download_url = std::env::var("OPENUSD_DOWNLOAD_URL")
            .unwrap_or_else(|_| DEFAULT_OPENUSD_DOWNLOAD_URL.to_string());
        // Replace a potential version placeholder in the URL
        let download_url = download_url.replace("${{VERSION}}", &openusd_version);

        // ENV: Determine whether to symlink or move the installation to the cache
        println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_SYMLINK_CACHE");
        let symlink_cache = built_different::parse_bool_env("OPENUSD_DOWNLOAD_SYMLINK_CACHE", true);

        // Determine the cache path based on the version of OpenUSD and the current build configuration
        let cache_path = determine_cache_path_openusd(&openusd_version);

        // Make OPENUSD_PATH environment variable point to the cache (used for default location of OpenUSD if OPENUSD_PATH is not set during runtime)
        println!("cargo:rustc-env=OPENUSD_PATH={}", cache_path.display());

        // Skip download if the cache is valid and download is not forced
        if !force_download && built_different::is_symlink_valid(&cache_path) {
            return Ok(cache_path);
        }

        // Determine the path where the OpenUSD source will be extracted
        let openusd_extract_path =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
                .join(format!("openusd{openusd_version}_source"));
        // Determine the installation path
        let openusd_install_path =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
                .join(format!("openusd{openusd_version}"));

        // Download and uncompress
        built_different::download_and_uncompress(
            &download_url,
            &openusd_extract_path,
            force_download,
        )?;

        // Locate the root of the OpenUSD source
        let openusd_src_path = openusd_extract_path.join(format!("OpenUSD-{openusd_version}"));

        // Apply compile-time patches
        built_different::apply_patches("patches/src", &openusd_src_path)?;

        // Locate the build script
        let build_script_path = openusd_src_path.join("build_scripts").join("build_usd.py");

        // Determine extra build arguments
        let mut extra_args: Vec<&str> = Vec::new();
        // - Select debug or release build variant
        #[cfg(debug_assertions)]
        {
            extra_args.push("--build-variant=debug"); // Alternative: --build-variant=relwithdebuginfo
            extra_args.push("--prefer-safety-over-speed");
        }
        #[cfg(not(debug_assertions))]
        {
            extra_args.push("--build-variant=release");
            extra_args.push("--prefer-speed-over-safety");
        }
        // - Disable C++11 ABI on Linux if requested
        #[cfg(all(target_family = "unix", not(feature = "use_cxx11_abi")))]
        extra_args.push("--use-cxx11-abi=0");
        // - Enable monolithic build if requested
        #[cfg(feature = "monolithic_lib")]
        extra_args.push("--build-monolithic");

        // Configure the prefix of the libraries (the default seems to be "libusd" for some reason)
        extra_args.push("--build-args=USD,\"-DPXR_LIB_PREFIX=lib\"");

        // Compile OpenUSD
        let output = std::process::Command::new("python3")
            .arg(build_script_path)
            .args([
                "--no-docs",
                "--no-tests",
                "--no-examples",
                "--no-tutorials",
                "--no-tools",
                "--no-usdview",
                #[cfg(feature = "link_python")]
                "--python",
                #[cfg(not(feature = "link_python"))]
                "--no-python",
            ])
            .args(extra_args)
            .arg(&openusd_install_path)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .output()?;
        let status = output.status;
        if !status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            panic!("Failed to compile OpenUSD source!\n{status}\n{stdout}\n{stderr}");
        }

        // Remove the source now that it is no longer needed
        std::fs::remove_dir_all(&openusd_src_path)?;
        std::fs::remove_dir_all(&openusd_install_path.join("src"))?;

        // Move OpenUSD to the cache or create a symlink
        if symlink_cache {
            built_different::create_symlink(&openusd_install_path, &cache_path)?;
        } else {
            if let Some(parent) = cache_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&openusd_install_path, &cache_path)?;
        }

        Ok(cache_path)
    }

    fn determine_cache_path_openusd(version: &str) -> std::path::PathBuf {
        // Determine the name of the build variant
        #[cfg(debug_assertions)]
        const BUILD_VARIANT: &str = "_debug";
        #[cfg(not(debug_assertions))]
        const BUILD_VARIANT: &str = "_release";

        // Determine if the build is monolithic
        #[cfg(feature = "monolithic_lib")]
        const IS_MONOLITHIC: &str = "_monolithic";
        #[cfg(not(feature = "monolithic_lib"))]
        const IS_MONOLITHIC: &str = "";

        // Determine if Python is linked
        #[cfg(feature = "link_python")]
        const WITH_PYTHON: &str = "_with_python";
        #[cfg(not(feature = "link_python"))]
        const WITH_PYTHON: &str = "";

        // Determine if C++11 ABI is used
        #[cfg(all(target_family = "unix", feature = "use_cxx11_abi"))]
        const WITH_CXX11_ABI: &str = "_cxx11";
        #[cfg(all(target_family = "unix", not(feature = "use_cxx11_abi")))]
        const WITH_CXX11_ABI: &str = "";

        // The root of the cache path is in the system's cache directory (or /tmp if not available)
        let cache_root = built_different::cache_dir().unwrap_or(std::path::PathBuf::from("/tmp"));

        // Use different path for each OpenUSD version and build configuration
        cache_root.join("openusd_rs").join(format!(
            "openusd{version}{BUILD_VARIANT}{WITH_CXX11_ABI}{IS_MONOLITHIC}{WITH_PYTHON}"
        ))
    }
}
