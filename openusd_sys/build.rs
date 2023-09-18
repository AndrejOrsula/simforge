/// List of libraries to link against
const LINK_LIBS: [&str; 2] = ["tbb", "usd_ms"];
/// List of link paths (`-L`) relative to the OPENUSD_PATH
const LINK_PATHS: [&str; 1] = ["lib"];
/// List of include paths (`-I`) relative to the OPENUSD_PATH
const INCLUDE_PATHS: [&str; 1] = ["include"];

fn main() {
    // Configure rebuild triggers based on environment variables
    println!("cargo:rerun-if-env-changed=OPENUSD_PATH");

    // Configure rebuild triggers based on file changes
    walkdir::WalkDir::new("src/ffi")
        .into_iter()
        .filter(|entry| {
            entry
                .as_ref()
                .map(|entry| {
                    entry.file_type().is_file()
                        && entry.path().extension() == Some("rs".as_ref())
                        && entry.path().file_name() != Some("mod.rs".as_ref())
                })
                .unwrap_or(false)
        })
        .for_each(|entry| {
            println!("cargo:rerun-if-changed={}", entry.unwrap().path().display());
        });

    // Locate OpenUSD (from environment variable or downloaded & compiled)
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
            // Panic if the environment variable is unset and download is disabled
            #[cfg(not(feature = "download_openusd"))]
            panic!(
                "Unable to locate OpenUSD installation. Please, specify the `OPENUSD_PATH` \
                environment variable. If you wish to automatically download it during the \
                build process, enable the `download_openusd` feature."
            );

            // If the `download_openusd` feature is enabled, download and compile OpenUSD
            #[cfg(feature = "download_openusd")]
            download_and_compile_openusd_source().unwrap()
        }
    };
    let openusd_path = openusd_path
        .to_str()
        .expect("Environment variable `OPENUSD_PATH` must be a valid UTF-8 string.");

    // Configure link libraries
    LINK_LIBS.into_iter().for_each(|lib| {
        println!("cargo:rustc-link-lib=dylib={lib}");
    });

    // Configure link paths
    let link_paths = LINK_PATHS
        .into_iter()
        .map(|path| format!("{openusd_path}/{path}"))
        .collect::<Vec<_>>();
    link_paths.clone().into_iter().for_each(|path| {
        println!("cargo:rustc-link-search={path}");
    });

    // Apply patches to the headers in a duplicate `include_patched` directory
    built_different::apply_patches_in_duplicate_dir(
        "patches/include",
        std::path::PathBuf::from(openusd_path).join("include"),
        std::path::PathBuf::from(openusd_path).join("include_patched"),
    )
    .unwrap();

    // Configure includes (order matters here)
    let include_paths_openusd_local = ["include"].into_iter().map(|path| format!("./{path}"));
    let include_paths_openusd_patched = ["include_patched"]
        .into_iter()
        .map(|path| format!("{openusd_path}/{path}"));
    let include_paths_openusd = INCLUDE_PATHS
        .into_iter()
        .map(|path| format!("{openusd_path}/{path}"));
    let include_paths = include_paths_openusd_local
        .chain(include_paths_openusd_patched)
        .chain(include_paths_openusd)
        .collect::<Vec<_>>();

    // // Generate bindings with `bindgen`
    // bindings::generate_bindgen(include_paths.clone()).unwrap();

    // Generate bindings with `autocxx`
    bindings::generate_autocxx(include_paths.clone()).unwrap();

    // Compile C++ code with `cpp`
    bindings::compile_cpp(include_paths, link_paths, LINK_LIBS).unwrap();
}

mod bindings {
    // pub fn generate_bindgen(
    //     include_paths: impl IntoIterator<Item = impl AsRef<str>>,
    // ) -> anyhow::Result<()> {
    //     bindgen::Builder::default()
    //         .header("include/openusd_sys/pxr_bindgen.h")
    //         .clang_args(&[
    //             "-x",
    //             "c++",
    //             "-std=c++17",
    //             "-stdlib=libstdc++",
    //             "-pthread",
    //             "-D_GLIBCXX_USE_CXX11_ABI=0",
    //             "-Wno-everything",
    //         ])
    //         .clang_args(
    //             include_paths
    //                 .into_iter()
    //                 .map(|path| format!("-I{}", path.as_ref()))
    //                 .collect::<Vec<_>>(),
    //         )
    //         .dynamic_link_require_all(true)
    //         .enable_cxx_namespaces()
    //         .allowlist_type(".*::UsdPrim")
    //         .parse_callbacks(Box::new(bindgen::CargoCallbacks))
    //         .generate()?
    //         .write_to_file(
    //             std::path::PathBuf::from(
    //                 std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()),
    //             )
    //             .join("bindgen.rs"),
    //         )?;
    //     Ok(())
    // }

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
                "-D_GLIBCXX_USE_CXX11_ABI=0",
                "-Wno-everything",
            ])
            .build()?
            .compiler("clang")
            .flag("-x")
            .flag("c++")
            .flag("-std=c++17")
            .cpp_set_stdlib(Some("stdc++"))
            .flag("-pthread")
            .define("_GLIBCXX_USE_CXX11_ABI", Some("0"))
            .flag("-Wno-everything")
            .compile("openusd_sys_autocxx");
        Ok(())
    }

    pub fn compile_cpp<'a>(
        include_paths: impl IntoIterator<Item = impl ToString>,
        link_paths: impl IntoIterator<Item = impl ToString>,
        link_libs: impl IntoIterator<Item = impl ToString> + Clone,
    ) -> anyhow::Result<()> {
        let mut cpp_builder = cpp_build::Config::new();
        let mut cpp_builder = cpp_builder
            .compiler("clang")
            .flag("-x")
            .flag("c++")
            .flag("-std=c++17")
            .cpp_set_stdlib(Some("stdc++"))
            .define("_GLIBCXX_USE_CXX11_ABI", Some("0"))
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

#[cfg(feature = "download_openusd")]
pub fn download_and_compile_openusd_source() -> anyhow::Result<std::path::PathBuf> {
    /// Default remote URL for downloading the OpenUSD
    const DEFAULT_DOWNLOAD_OPENUSD_REMOTE_SOURCE: &str =
        "https://github.com/PixarAnimationStudios/OpenUSD/archive/refs/tags";
    /// Default remote file to download the OpenUSD
    const DEFAULT_DOWNLOAD_OPENUSD_REMOTE_FILE_SOURCE: &str = "v23.08.tar.gz";

    // Configure additional rebuild triggers based on environment variables
    println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_FORCE");
    println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_REMOTE");
    println!("cargo:rerun-if-env-changed=OPENUSD_DOWNLOAD_REMOTE_FILE");

    // Determine the cache path
    let cache_path = built_different::cache_dir()
        .unwrap_or(std::path::PathBuf::from("/tmp"))
        .join("openusd-rs-sys")
        .join("openusd");
    #[cfg(debug_assertions)]
    let cache_path = cache_path.join("debug");
    #[cfg(not(debug_assertions))]
    let cache_path = cache_path.join("release");

    // Update OPENUSD_PATH environment variable
    println!(
        "cargo:rustc-env=OPENUSD_PATH={}",
        cache_path.display().to_string()
    );

    // Skip download if the cache is valid and download is not forced
    let force_download = built_different::parse_bool_env("OPENUSD_DOWNLOAD_FORCE");
    if !force_download && built_different::is_symlink_valid(&cache_path) {
        return Ok(cache_path);
    }

    // Determine the URL to download from
    let openusd_download_remote = std::env::var("OPENUSD_DOWNLOAD_REMOTE")
        .unwrap_or_else(|_| DEFAULT_DOWNLOAD_OPENUSD_REMOTE_SOURCE.to_string());
    let openusd_download_remote_file = std::env::var("OPENUSD_DOWNLOAD_REMOTE_FILE")
        .unwrap_or_else(|_| DEFAULT_DOWNLOAD_OPENUSD_REMOTE_FILE_SOURCE.to_string());
    let url = format!("{openusd_download_remote}/{openusd_download_remote_file}");

    // Determine download path (uncompressed)
    let openusd_src_path =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
            .join("openusd_src");

    // Download
    built_different::download_and_uncompress(&url, &openusd_src_path, force_download)?;

    // Determine the installation path
    let openusd_path =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
            .join("openusd");

    // Compile
    let openusd_version = openusd_download_remote_file
        .strip_prefix("v")
        .unwrap_or_else(|| &openusd_download_remote_file)
        .split(".")
        .filter(|s| s.parse::<u32>().is_ok())
        .collect::<Vec<_>>()
        .join(".");
    let openusd_src_path = openusd_src_path.join(format!("OpenUSD-{openusd_version}"));
    let build_script_path = openusd_src_path.join("build_scripts").join("build_usd.py");

    // Apply compile-time patches
    built_different::apply_patches("patches/src", &openusd_src_path)?;

    // Determine extra build arguments
    // - Select debug or release
    let mut extra_args: Vec<&str> = Vec::with_capacity(3);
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
    // - Disable C++11 ABI on Linux
    #[cfg(target_family = "unix")]
    {
        extra_args.push("--use-cxx11-abi=0");
    }

    let result = std::process::Command::new("python3")
        .arg(build_script_path)
        .args([
            "--build-monolithic",
            "--no-tests",
            "--no-examples",
            "--no-tutorials",
            "--no-tools",
            "--no-docs",
            "--no-python-docs",
            "--no-python",
            "--no-debug-python",
            "--no-imaging",
            "--no-ptex",
            "--no-openvdb",
            "--no-usdview",
            "--no-embree",
            "--no-prman",
            "--no-openimageio",
            "--no-opencolorio",
            "--no-alembic",
            "--no-hdf5",
            "--no-draco",
            "--no-materialx",
            "--quiet",
        ])
        .args(extra_args)
        .arg(&openusd_path)
        .status()
        .unwrap();
    assert!(result.success());

    // Remove the source
    std::fs::remove_dir_all(&openusd_src_path)?;

    // Create a symbolic link to the cache
    built_different::create_symlink(&openusd_path, &cache_path)?;

    Ok(cache_path)
}
