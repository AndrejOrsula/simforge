/// List of libraries to link against
const LINK_LIBS: [&str; 3] = ["carb", "omniclient", "omniverse_connection"];
/// List of link paths (`-L`) relative to the CARB_APP_PATH
const LINK_PATHS: [&str; 2] = [".", "extscore/omni.client/bin/deps"];
/// List of include paths (`-I`) relative to the CARB_APP_PATH
const INCLUDE_PATHS: [&str; 4] = [
    "dev/fabric/include",
    "dev/gsl/include",
    "dev/include",
    "dev/ogn/include",
    // "exts/omni.kit.pip_archive/pip_prebundle/numpy/core/include",
    // "exts/omni.kit.scene_view.usd/include",
    // "exts/omni.mtlx/libraries/stdlib/genosl/include",
    // "exts/omni.syntheticdata/include",
    // "exts/omni.usd.libs/materialx/libraries/stdlib/genosl/include",
    // "exts/usdrt.scenegraph/include",
];

fn main() {
    // Configure rebuild triggers based on environment variables
    println!("cargo:rerun-if-env-changed=CARB_APP_PATH");

    // Configure rebuild triggers based on file changes
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=include/carb.h");
    println!("cargo:rerun-if-changed=include/omni.h");

    // Otherwise, get the path from the `CARB_APP_PATH` environment variable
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
            // Otherwise, get the path from the `CARB_APP_PATH` environment variable
            #[cfg(not(feature = "download_kit_sdk"))]
            panic!(
                "Unable to locate Carbonite application (Kit SDK). Please, specify the \
                `CARB_APP_PATH` environment variable. If you wish to automatically download \
                it during the build process, enable the `download_kit_sdk` feature."
            );

            // If the `download_kit_sdk` feature is enabled, download the carb app
            #[cfg(feature = "download_kit_sdk")]
            download::download_carb_app().unwrap()
        }
    };

    // Convert the path to a string slice
    let carb_app_path = carb_app_path
        .to_str()
        .expect("Environment variable `CARB_APP_PATH` must be a valid UTF-8 string.");

    // Configure link libraries
    LINK_LIBS.into_iter().for_each(|lib| {
        println!("cargo:rustc-link-lib=dylib={lib}");
    });

    // Configure link paths
    let link_paths = LINK_PATHS
        .into_iter()
        .map(|path| format!("{carb_app_path}/{path}"))
        .collect::<Vec<_>>();
    link_paths.clone().into_iter().for_each(|path| {
        println!("cargo:rustc-link-search={path}");
    });

    // Configure includes
    let include_paths = INCLUDE_PATHS
        .into_iter()
        .map(|path| format!("{carb_app_path}/{path}"));

    // Generate bindings with `bindgen`
    bindings::generate_bindgen(include_paths.clone()).unwrap();

    // Generate bindings with `autocxx`
    bindings::generate_autocxx(include_paths.clone()).unwrap();

    // Compile C++ code with `cpp`
    bindings::compile_cpp(include_paths, link_paths, LINK_LIBS).unwrap();
}

mod bindings {
    pub fn generate_bindgen(
        include_paths: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> anyhow::Result<()> {
        bindgen::Builder::default()
            .header("include/carb.h")
            .header("include/omni.h")
            .clang_arg("-x")
            .clang_arg("c++")
            .clang_arg("-std=c++17")
            .clang_args(
                include_paths
                    .into_iter()
                    .map(|path| format!("-I{}", path.as_ref()))
                    .collect::<Vec<_>>(),
            )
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
        autocxx_build::Builder::new("src/ffi.rs", include_paths.into_iter())
            .build()?
            .compiler("clang")
            .flag("-x")
            .flag("c++")
            .flag("-std=c++17")
            .flag("-Wno-deprecated-declarations")
            .flag("-Wno-missing-field-initializers")
            .flag("-Wno-unknown-warning-option")
            .flag("-Wno-unused-parameter")
            .flag("-Wno-delete-abstract-non-virtual-dtor")
            .compile("omni-sys-autocxx");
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
            .flag("-std=c++17");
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

#[cfg(feature = "download_kit_sdk")]
mod download {
    /// Default remote URL for downloading the carb app
    const DEFAULT_DOWNLOAD_CARB_APP_REMOTE: &str = "https://d4i3qtqj3r0z5.cloudfront.net";
    /// Default remote file to download the carb app
    const DEFAULT_DOWNLOAD_CARB_APP_REMOTE_FILE: &str =
        "kit-sdk%40105.0.2%2Brelease.109459.e3a297f7.tc.linux-x86_64.release.7z";

    pub fn download_carb_app() -> anyhow::Result<std::path::PathBuf> {
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_FORCE");
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_REMOTE");
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_REMOTE_FILE");

        // Determine the URL to download from
        let carb_app_download_remote = std::env::var("CARB_APP_DOWNLOAD_REMOTE")
            .unwrap_or_else(|_| DEFAULT_DOWNLOAD_CARB_APP_REMOTE.to_string());
        let carb_app_download_remote_file = std::env::var("CARB_APP_DOWNLOAD_REMOTE_FILE")
            .unwrap_or_else(|_| DEFAULT_DOWNLOAD_CARB_APP_REMOTE_FILE.to_string());
        let url = format!("{carb_app_download_remote}/{carb_app_download_remote_file}");

        // Determine the output paths (real and cache)
        let carb_app_path =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| unreachable!()))
                .join("kit-sdk");
        let cache_path = dirs::cache_dir()
            .unwrap_or(std::path::PathBuf::from("/tmp"))
            .join("ov")
            .join("omni-rs-sys")
            .join("kit-sdk");

        // Download
        let force_download = crate::utils::parse_bool_env("CARB_APP_DOWNLOAD_FORCE");
        download_and_uncompress_7z(&url, carb_app_path, &cache_path, force_download)?;

        // Update CARB_APP_PATH environment variable
        println!(
            "cargo:rustc-env=CARB_APP_PATH={}",
            cache_path.display().to_string()
        );

        Ok(cache_path)
    }

    fn download_and_uncompress_7z(
        url: &str,
        output_path: impl AsRef<std::path::Path>,
        cache_path: impl AsRef<std::path::Path>,
        force_download: bool,
    ) -> anyhow::Result<()> {
        let output_path = output_path.as_ref();
        let cache_path = cache_path.as_ref();

        // Determine the output path for the compressed file based on the URL
        let output_path_compressed = output_path
            .parent()
            .unwrap_or(output_path)
            .join(url.split("/").last().unwrap_or_else(|| {
                output_path
                    .file_name()
                    .unwrap_or(std::ffi::OsStr::new("out_compressed"))
                    .to_str()
                    .unwrap_or("out_compressed")
            }))
            .with_extension("7z");

        // Determine if the cache is valid
        let is_cache_valid = if cache_path.exists() {
            if let Ok(link_path) = std::fs::read_link(&cache_path) {
                link_path.is_dir()
            } else {
                false
            }
        } else {
            false
        };

        let should_download = match (
            force_download,
            is_cache_valid,
            output_path.exists(),
            output_path_compressed.exists(),
        ) {
            // If force_download is true, always download
            (true, ..) => true,
            // If the cache is valid, nothing needs to be done
            (_, true, ..) => false,
            // If the output_path exists and output_path_compressed does not, nothing needs to be done
            (.., true, false) => false,
            _ => true,
        };

        if should_download {
            // Download
            tokio::runtime::Runtime::new()?
                .block_on(download_binary_file(url, &output_path_compressed))?;
        } else {
            // Assume that the file is already decompressed
            return Ok(());
        }

        // Decompress
        compress_tools::uncompress_archive(
            std::fs::File::open(output_path_compressed.clone())?,
            output_path,
            compress_tools::Ownership::Preserve,
        )?;

        // Remove the compressed file (no longer needed)
        std::fs::remove_file(output_path_compressed)?;

        // Create a symbolic link to the cache
        std::fs::create_dir_all(cache_path.parent().unwrap())?;
        #[cfg(target_family = "unix")]
        std::os::unix::fs::symlink(output_path, cache_path)?;
        #[cfg(target_family = "windows")]
        std::os::windows::fs::symlink_dir(output_path, cache_path)?;

        Ok(())
    }

    async fn download_binary_file(
        url: &str,
        output: impl AsRef<std::path::Path>,
    ) -> anyhow::Result<()> {
        let response = reqwest::get(url).await?;
        let mut reader = std::io::Cursor::new(response.bytes().await?);

        let mut output_file = std::fs::File::create(output.as_ref())?;
        std::io::copy(&mut reader, &mut output_file)?;

        Ok(())
    }
}

#[allow(dead_code)]
mod utils {
    pub fn parse_bool_env(name: &str) -> bool {
        match std::env::var(name) {
            Ok(val) => match val.to_lowercase().as_str() {
                "" | "0" | "false" | "f" | "no" | "n" | "off" => false,
                _ => true,
            },
            Err(_) => false,
        }
    }
}
