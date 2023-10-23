/// List of libraries to link against (`-l`)
const LINK_LIBS: [&str; 4] = ["carb", "omni.usd", "omniclient", "omniverse_connection"];

/// List of link paths (`-L`), either absolute or relative to the CARB_APP_PATH
const LINK_PATHS: [&str; 6] = [
    ".",                                  // carb
    "exts/omni.usd.core/bin",             // omni.usd
    "exts/omni.usd.libs/bin",             // OpenUSD libs
    "exts/omni.usd.schema.audio/bin",     // omniAudioSchema
    "exts/omni.usd.schema.semantics/bin", // semanticAPI
    "extscore/omni.client/bin/deps",      // omniclient & omniverse_connection
];

/// List of include paths (`-I`), either absolute or relative to the CARB_APP_PATH
const INCLUDE_PATHS_CARB_APP: [&str; 4] = [
    "dev/include",
    "dev/fabric/include",
    "dev/gsl/include",
    "dev/ogn/include",
];
/// List of include paths (`-I`), either absolute or relative to the OPENUSD_PATH
const INCLUDE_PATHS_OPENUSD: [&str; 1] = ["include"];

fn main() {
    // Configure rebuild triggers based on environment variables
    println!("cargo:rerun-if-env-changed=CARB_APP_PATH");

    // Get path to the OpenUSD installation
    let openusd_path = openusd_sys::openusd_path();
    // Verify that the OpenUSD installation contains the required subdirectories
    for path in INCLUDE_PATHS_OPENUSD {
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

    // Locate Carbonite (either from environment variable or vendored)
    let carb_app_path = {
        if let Some(carb_app_path) = std::env::var_os("CARB_APP_PATH") {
            let carb_app_path = std::path::PathBuf::from(carb_app_path);
            if !carb_app_path.is_dir() {
                panic!(
                    "Environment variable `CARB_APP_PATH` does not point to a valid directory: `{}`",
                    carb_app_path.display()
                );
            }
            carb_app_path
        } else {
            // Panic if the environment variable is unset and download is disabled
            #[cfg(not(feature = "vendored"))]
            panic!(
                "Unable to locate Carbonite application (Kit SDK). Please, specify the \
                `CARB_APP_PATH` environment variable. If you wish to automatically download \
                it during the build process, enable the `vendored` feature."
            );

            // If the `vendored` feature is enabled, download Carbonite
            #[cfg(feature = "vendored")]
            vendored::download_carb_app().unwrap()
        }
    };
    // Verify that the Carbonite installation contains the required subdirectories
    for path in LINK_PATHS {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() {
            continue;
        }
        let link_path = carb_app_path.join(path);
        if !link_path.is_dir() {
            panic!(
                "The Carbonite installation does not contain the required link path: `{}`",
                link_path.display()
            );
        }
    }
    for path in INCLUDE_PATHS_CARB_APP {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() {
            continue;
        }
        let include_path = carb_app_path.join(path);
        if !include_path.is_dir() {
            panic!(
                "The Carbonite installation does not contain the required include path: `{}`",
                include_path.display()
            );
        }
    }

    // Configure link libraries
    LINK_LIBS.into_iter().for_each(|lib| {
        println!("cargo:rustc-link-lib=dylib={lib}");
    });

    // Cargo automatically adds link search paths to the dynamic library search path only for paths within OUT_DIR
    // Therefore, we create a symbolic link to the library within OUT_DIR instead if configuring link paths directly
    // In this way, dynamic library search paths do not need to be set manually when executing binaries through Cargo
    let carb_app_path_out_dir =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
            .join("deps")
            .join("lib")
            .join(carb_app_path.file_name().unwrap());
    if !carb_app_path_out_dir.is_dir() {
        built_different::create_symlink(&carb_app_path, &carb_app_path_out_dir, true).unwrap();
    }
    LINK_PATHS.into_iter().for_each(|path| {
        let mut path = std::path::PathBuf::from(path);
        if path.is_relative() {
            path = carb_app_path_out_dir.join(path);
        }
        println!("cargo:rustc-link-search={}", path.display());
    });

    // Apply patches to the headers in a duplicate `include_patched_rs` directory
    built_different::apply_file_patches(
        "patches/include",
        carb_app_path.join("dev").join("include"),
        carb_app_path.join("dev").join("include_patched_rs"),
        true,
    )
    .unwrap();

    // Configure includes
    let include_paths_carb_app_local = [std::path::PathBuf::from("./include")];
    let include_paths_carb_app_patched = [carb_app_path.join("dev").join("include_patched_rs")];
    let include_paths_carb_app = INCLUDE_PATHS_CARB_APP.into_iter().map(|path| {
        let path = std::path::PathBuf::from(path);
        if path.is_relative() {
            carb_app_path.join(path)
        } else {
            path
        }
    });
    let include_paths_openusd_patched = [openusd_path.join("include_patched_rs")];
    let include_paths_openusd = INCLUDE_PATHS_OPENUSD.into_iter().map(|path| {
        let path = std::path::PathBuf::from(path);
        if path.is_relative() {
            openusd_path.join(path)
        } else {
            path
        }
    });
    let include_paths_python = python_config::PythonConfig::new().include_paths().unwrap();
    let include_paths = include_paths_carb_app_local
        .into_iter()
        .chain(include_paths_carb_app_patched)
        .chain(include_paths_carb_app)
        .chain(include_paths_openusd_patched)
        .chain(include_paths_openusd)
        .chain(include_paths_python)
        .collect::<Vec<_>>();

    // Generate bindings with `bindgen`
    bindings::generate_bindgen(include_paths.clone()).unwrap();

    // Generate bindings with `autocxx`
    bindings::generate_autocxx(include_paths.clone()).unwrap();

    // Compile C++ code with `cpp`
    bindings::compile_cpp(include_paths).unwrap();
}

mod bindings {
    pub fn generate_bindgen(
        include_paths: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
    ) -> anyhow::Result<()> {
        bindgen::Builder::default()
            .header("include/omniverse_sys/omni.h")
            .clang_args(&[
                "-x",
                "c++",
                "-std=c++17",
                "-stdlib=libstdc++",
                "-pthread",
                "-D_GLIBCXX_USE_CXX11_ABI=0",
                "-Wno-everything",
            ])
            .clang_args(
                include_paths
                    .into_iter()
                    .map(|path| format!("-I{}", path.as_ref().to_string_lossy()))
                    .collect::<Vec<_>>(),
            )
            .dynamic_link_require_all(true)
            .enable_cxx_namespaces()
            .allowlist_type("carb::PluginLoadingDesc")
            .allowlist_type("omni::kit::AppDesc")
            .allowlist_type("omni::kit::PlatformInfo")
            .allowlist_type("omni::kit::RunLoop")
            .rustified_enum("omni::kit::RestartArgsPolicy")
            .parse_callbacks(Box::new(bindgen::CargoCallbacks))
            .generate()?
            .write_to_file(
                std::path::PathBuf::from(
                    std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()),
                )
                .join("bindgen.rs"),
            )?;
        Ok(())
    }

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
            .compile("omniverse_sys_autocxx");
        Ok(())
    }

    pub fn compile_cpp<'a>(
        include_paths: impl IntoIterator<Item = impl AsRef<std::path::Path>>,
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
            .define("_GLIBCXX_USE_CXX11_ABI", Some("0"))
            .flag("-pthread")
            .flag("-Wno-everything");
        for path in include_paths.into_iter() {
            cpp_builder = cpp_builder.include(path);
        }
        cpp_builder.build("src/lib.rs");
        Ok(())
    }
}

#[cfg(feature = "vendored")]
mod vendored {
    pub fn download_carb_app() -> anyhow::Result<std::path::PathBuf> {
        // ENV: Determine if the download should be forced regardless of the cache validity
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_FORCE");
        let force_download = built_different::parse_bool_env("CARB_APP_DOWNLOAD_FORCE", false);

        // ENV: Determine the version of Carbonite to download
        const DEFAULT_CARB_APP_DOWNLOAD_VERSION: &str = "105.1";
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_VERSION");
        let carb_app_version = std::env::var("CARB_APP_DOWNLOAD_VERSION")
            .unwrap_or_else(|_| DEFAULT_CARB_APP_DOWNLOAD_VERSION.to_string());

        // ENV: Determine the version of Carbonite to download
        const DEFAULT_CARB_APP_DOWNLOAD_BUILD_HASH: &str = "release.129498.98d86eae";
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_BUILD_HASH");
        let carb_app_build_hash = std::env::var("CARB_APP_DOWNLOAD_BUILD_HASH")
            .unwrap_or_else(|_| DEFAULT_CARB_APP_DOWNLOAD_BUILD_HASH.to_string());

        // ENV: Determine the URL from which download Carbonite
        // TODO: Find a better URL for Carbonite
        const DEFAULT_CARB_APP_DOWNLOAD_URL: &str =
        "https://d4i3qtqj3r0z5.cloudfront.net/kit-sdk%40${{VERSION}}%2B${{BUILD_HASH}}.tc.linux-x86_64.release.7z";
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_URL");
        let download_url = std::env::var("CARB_APP_DOWNLOAD_URL")
            .unwrap_or_else(|_| DEFAULT_CARB_APP_DOWNLOAD_URL.to_string());
        // Replace a potential version and build hash placeholders in the URL
        let download_url = download_url.replace("${{VERSION}}", &carb_app_version);
        let download_url = download_url.replace("${{BUILD_HASH}}", &carb_app_build_hash);

        // ENV: Determine whether to symlink or move the installation to the cache
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_SYMLINK_CACHE");
        let symlink_cache =
            built_different::parse_bool_env("CARB_APP_DOWNLOAD_SYMLINK_CACHE", true);

        // Determine the cache path based on the version of Carbonite
        let cache_path = determine_cache_path_carb_app(&carb_app_version);

        // Make CARB_APP_PATH environment variable point to the cache (used for default location of Carbonite if CARB_APP_PATH is not set during runtime)
        println!(
            "cargo:rustc-env=CARB_APP_PATH={}",
            cache_path.display().to_string()
        );

        // Skip download if the cache is valid and download is not forced
        if !force_download && (std::fs::read_link(&cache_path).is_ok() || cache_path.is_dir()) {
            return Ok(cache_path);
        }

        // Determine the path where the Carbonite will be extracted
        let carb_app_path =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
                .join(format!("kit-sdk{carb_app_version}"));

        // Download and uncompress
        built_different::download_and_uncompress(&download_url, &carb_app_path, force_download)?;

        // Move Carbonite to the cache or create a symlink
        if symlink_cache && cache_path.exists() {
            built_different::create_symlink(&carb_app_path, &cache_path, true)?;
        } else {
            if let Some(parent) = cache_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&carb_app_path, &cache_path)?;
        }

        Ok(cache_path)
    }

    pub fn determine_cache_path_carb_app(version: &str) -> std::path::PathBuf {
        // The root of the cache path is in the system's cache directory (or /tmp if not available)
        let cache_root = built_different::cache_dir().unwrap_or(std::path::PathBuf::from("/tmp"));

        // Use different path for each Carbonite version and build configuration
        cache_root
            .join("omniverse_rs")
            .join(format!("kit-sdk{version}"))
    }
}
