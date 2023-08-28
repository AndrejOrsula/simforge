use std::{
    env,
    ffi::OsStr,
    fs::File,
    io,
    path::{Path, PathBuf},
};

const DEFAULT_CARB_APP_DOWNLOAD_REMOTE: &str = "https://d4i3qtqj3r0z5.cloudfront.net";
const DEFAULT_CARB_APP_DOWNLOAD_REMOTE_FILE: &str =
    "kit-sdk%40105.0.2%2Brelease.109459.e3a297f7.tc.linux-x86_64.release.7z";
const CARB_APP_NAME: &str = "kit-sdk";

fn main() -> anyhow::Result<()> {
    // Configure rebuild triggers based on file changes
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=include/carb.h");
    println!("cargo:rerun-if-changed=include/omni.h");

    // Determine path to the carb app (CARB_APP_PATH or download) //
    println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD");
    println!("cargo:rerun-if-env-changed=CARB_APP_FORCE_DOWNLOAD");
    let download = parse_bool_env("CARB_APP_DOWNLOAD");
    let force_download = parse_bool_env("CARB_APP_FORCE_DOWNLOAD");

    let carb_app_path = if download || force_download {
        // Determine the URL to download from
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_REMOTE");
        println!("cargo:rerun-if-env-changed=CARB_APP_DOWNLOAD_REMOTE");
        let carb_app_download_remote = std::env::var("CARB_APP_DOWNLOAD_REMOTE")
            .unwrap_or_else(|_| DEFAULT_CARB_APP_DOWNLOAD_REMOTE.to_string());
        let carb_app_download_remote_file = std::env::var("CARB_APP_DOWNLOAD_REMOTE_FILE")
            .unwrap_or_else(|_| DEFAULT_CARB_APP_DOWNLOAD_REMOTE_FILE.to_string());
        let url = format!("{carb_app_download_remote}/{carb_app_download_remote_file}");

        // Download
        let carb_app_path = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR must be defined"))
            .join(CARB_APP_NAME);
        download_and_decompress_sevenz(&url, &carb_app_path, force_download)?;

        carb_app_path
    } else {
        println!("cargo:rerun-if-env-changed=CARB_APP_PATH");
        if let Some(carb_app_path) = std::env::var_os("CARB_APP_PATH") {
            PathBuf::from(carb_app_path)
        } else {
            panic!(
                "Unable to find kit-sdk. Please set `CARB_APP_PATH` to the path of your `kit-sdk` \
                 installation or enable download via `CARB_APP_DOWNLOAD=true`."
            );
        }
    };
    let carb_app_path = carb_app_path
        .to_str()
        .expect("CARB_APP_PATH must be a valid UTF-8 string.");

    // Configure includes
    let include_paths = [
        format!("{carb_app_path}/dev/fabric/include"),
        format!("{carb_app_path}/dev/gsl/include"),
        format!("{carb_app_path}/dev/include"),
        format!("{carb_app_path}/dev/ogn/include"),
        // format!("{carb_app_path}/exts/omni.kit.pip_archive/pip_prebundle/numpy/core/include"),
        // format!("{carb_app_path}/exts/omni.kit.scene_view.usd/include"),
        // format!("{carb_app_path}/exts/omni.mtlx/libraries/stdlib/genosl/include"),
        // format!("{carb_app_path}/exts/omni.syntheticdata/include"),
        // format!("{carb_app_path}/exts/omni.usd.libs/materialx/libraries/stdlib/genosl/include"),
        // format!("{carb_app_path}/exts/usdrt.scenegraph/include"),
    ];

    // Configure link libraries
    let link_libs = ["carb", "omniclient", "omniverse_connection"];
    for lib in link_libs {
        println!("cargo:rustc-link-lib=dylib={}", lib);
    }

    // Configure link paths
    let link_paths = [
        format!("{carb_app_path}"),
        format!("{carb_app_path}/extscore/omni.client/bin/deps"),
    ];
    for path in &link_paths {
        println!("cargo:rustc-link-search={}", path);
    }
    println!("cargo:rustc-env=LD_LIBRARY_PATH={}", link_paths.join(":"));
    // println!("cargo:rustc-env=LD_PRELOAD={carb_app_path}/libcarb.so");

    // Generate bindings with `bindgen`
    bindgen::Builder::default()
        .header("include/carb.h")
        .header("include/omni.h")
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .clang_args(
            include_paths
                .iter()
                .map(|path| format!("-I{}", path))
                .collect::<Vec<String>>(),
        )
        .allowlist_type("carb::PluginLoadingDesc")
        .allowlist_type("omni::kit::AppDesc")
        .allowlist_type("omni::kit::PlatformInfo")
        .allowlist_type("omni::kit::RunLoop")
        .rustified_enum("omni::kit::RestartArgsPolicy")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()?
        .write_to_file(
            PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be defined")).join("bindgen.rs"),
        )?;

    // Generate bindings with `autocxx`
    autocxx_build::Builder::new("src/ffi.rs", include_paths.clone())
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
        .compile("omni-sys");

    // Compile C++ code with `cpp`
    let mut cpp_builder = cpp_build::Config::new();
    let mut cpp_builder = cpp_builder
        .compiler("clang")
        .flag("-x")
        .flag("c++")
        .flag("-std=c++17");
    for path in &include_paths {
        cpp_builder = cpp_builder.include(&path);
    }
    for path in &link_paths {
        for lib in link_libs {
            let object = Path::new(path).join(format!("lib{lib}.so"));
            if object.is_file() {
                cpp_builder = cpp_builder.object(object);
            }
        }
    }
    cpp_builder.build("src/lib.rs");

    Ok(())
}

fn download_and_decompress_sevenz(
    url: &str,
    output_path: impl AsRef<Path>,
    force_download: bool,
) -> anyhow::Result<()> {
    let output_path = output_path.as_ref();

    // Determine the output path for the compressed file based on the URL
    let output_path_compressed = output_path
        .parent()
        .unwrap_or(output_path)
        .join(url.split("/").last().unwrap_or_else(|| {
            output_path
                .file_name()
                .unwrap_or(OsStr::new("out"))
                .to_str()
                .unwrap_or("out")
        }))
        .with_extension("7z");

    let should_download = match (
        force_download,
        output_path.exists(),
        output_path_compressed.exists(),
    ) {
        // If force_download is true, always download
        (true, _, _) => true,
        // If the output_path exists and output_path_compressed does not, nothing needs to be done
        (_, true, false) => false,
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
    sevenz_rust::decompress_file(&output_path_compressed, output_path)?;

    // Remove the compressed file (no longer needed)
    std::fs::remove_file(output_path_compressed)?;

    Ok(())
}

async fn download_binary_file(url: &str, output: impl AsRef<Path>) -> anyhow::Result<()> {
    let response = reqwest::get(url).await?;
    let mut reader = std::io::Cursor::new(response.bytes().await?);

    let mut output_file = File::create(output.as_ref())?;
    io::copy(&mut reader, &mut output_file)?;

    Ok(())
}

fn parse_bool_env(name: &str) -> bool {
    match std::env::var(name) {
        Ok(val) => match val.to_lowercase().as_str() {
            "" | "0" | "false" | "f" | "no" | "n" | "off" => false,
            _ => true,
        },
        Err(_) => false,
    }
}

// cpp_builder.object(format!("{carb_app_path}/exts/omni.activity.ui/bin/libomni.activity.ui.bar.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.appwindow/bin/libomni.appwindow.tests.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.graph.exec/bin/libomni.graph.exec.tests.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libdice.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_application_layer_application_layer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_application_layer_canvas_infrastructure.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_application_layer_command_database.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_application_layer_data_analysis_and_processing.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_application_layer_io.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_builtins.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_plugin_base_importer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_plugin_e57_importer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.index.libs/bin/nvindex-libs/libnvindex_plugin_openvdb_integration.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/aix.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/axf_importer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/cb_importer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/ct.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/iray_bridge_client.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/iray_bridge_server.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/iray_dds.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/iray_openimageio.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libFlxCore64.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libiray.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libirt.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libneuray.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libnvindex.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libnvindex_application_layer_application_layer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libnvindex_application_layer_io.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/libnvindex_plugin_openvdb_integration.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/mi_exporter.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/mi_importer.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/nvcuvid_video_decoder.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/iray/screen_video.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/mdl-distiller/mdl_distiller.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.iray.libs/bin/mdl-distiller/mdl_lod_distiller.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.debug.python/debugpy/_vendored/pydevd/pydevd_attach_to_process/attach_linux_amd64.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.exec.core/bin/libomni.kit.exec.core.tests.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.pip_archive/pip_prebundle/numpy.libs/libopenblas64_p-r0-742d56dc.3.20.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.renderer.imgui/bin/libimgui.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.renderer.imgui/bin/libomni.kit.ui.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.scene_view.opengl/bin/libomni.kit.scene_view.opengl.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libNvStreamBase.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libPoco.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libStreamClientRtc.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libStreamClientShared.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libStreamServerMonolithic.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libStreamServerRtc.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libnvcuvid.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.streamsdk.plugins/bin/libnvidia-encode.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.telemetry/omni.telemetry.transmitter/libcarb.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.widget.inspector/bin/libomni.kit.widget.inspector.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.widget.opengl/bin/libomni.kit.widget.opengl.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.widget.opengl/bin/libomni.kit.widget.opengl.tests.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.kit.widget.text_editor/bin/libomni.kit.widget.text_editor.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.ui/bin/libomni.ui.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.ui.scene/bin/libomni.ui.scene.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.core/bin/libomni.usd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libHalf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libIex.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libIexMath.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libIlmThread.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libImath.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libar.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libarch.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libcameraUtil.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libgarch.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libgeomUtil.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libgf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libglf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhdGp.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhdMtlx.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhdSt.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhdsi.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhdx.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhgi.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhgiGL.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhgiInterop.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libhio.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libjs.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libkind.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libndr.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libpcp.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libplug.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libpxOsd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libsdf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libsdr.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libtf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libtrace.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdGeom.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdHydra.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdImaging.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdImagingGL.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdLux.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdMedia.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdMtlx.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdPhysics.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdRender.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdRi.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdShade.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdSkel.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdSkelImaging.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdUI.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdUtils.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdVol.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libusdVolImaging.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libvt.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/libwork.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/usd/hdStorm.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/usd/usdAbc.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/usd/usdDraco.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/bin/usd/usdShaders.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Ar/_ar.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/CameraUtil/_cameraUtil.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Garch/_garch.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/GeomUtil/_geomUtil.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Gf/_gf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Glf/_glf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Kind/_kind.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Ndr/_ndr.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Pcp/_pcp.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Plug/_plug.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/PxOsd/_pxOsd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Sdf/_sdf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Sdr/_sdr.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Tf/_tf.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Trace/_trace.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Usd/_usd.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdAbc/_usdAbc.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdAppUtils/_usdAppUtils.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdBakeMtlx/_usdBakeMtlx.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdDraco/_usdDraco.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdGeom/_usdGeom.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdHydra/_usdHydra.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdImagingGL/_usdImagingGL.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdLux/_usdLux.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdMdl/_usdMdl.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdMedia/_usdMedia.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdMtlx/_usdMtlx.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdPhysics/_usdPhysics.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdProc/_usdProc.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdRender/_usdRender.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdResolverExample/_usdResolverExample.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdRi/_usdRi.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdSchemaExamples/_usdSchemaExamples.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdShade/_usdShade.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdSkel/_usdSkel.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdUI/_usdUI.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdUtils/_usdUtils.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/UsdVol/_usdVol.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Vt/_vt.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.libs/pxr/Work/_work.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/bin/libanimationSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/bin/libanimationSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/bin/libomniSkelSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/bin/libretargetingSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/bin/libretargetingSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/pxr/AnimationSchema/_animationSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/pxr/AnimationSchemaTools/_animationSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/pxr/OmniSkelSchema/_omniSkelSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/pxr/RetargetingSchema/_retargetingSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.anim/pxr/RetargetingSchemaTools/_retargetingSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.audio/bin/libomniAudioSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.audio/pxr/OmniAudioSchema/_omniAudioSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.geospatial/OmniGeospatialSchema/_omniGeospatialSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.geospatial/bin/libomniGeospatialSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omnigraph/bin/libomniGraphSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omnigraph/bin/libomniGraphSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omnigraph/pxr/OmniGraphSchema/_omniGraphSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omnigraph/pxr/OmniGraphSchemaTools/_omniGraphSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omniscripting/bin/libomniScriptingSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omniscripting/bin/libomniScriptingSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omniscripting/pxr/OmniScriptingSchema/_omniScriptingSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.omniscripting/pxr/OmniScriptingSchemaTools/_omniScriptingSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.semantics/bin/libsemanticAPI.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd.schema.semantics/pxr/Semantics/_semanticAPI.so"));
// cpp_builder.object(format!("{carb_app_path}/exts/omni.usd_resolver/bin/libomni_usd_resolver.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.physx-105.0.15-5.1/bin/libPVDRuntime_64.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.physx-105.0.15-5.1/bin/libPhysXGpu_64.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.physx.pvd-105.0.15-5.1/bin/libPVDRuntime_64.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.forcefield/bin/libforceFieldSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.forcefield/pxr/ForceFieldSchema/_forceFieldSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.physx/bin/libphysicsSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.physx/bin/libphysxSchema.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.physx/pxr/PhysicsSchemaTools/_physicsSchemaTools.so"));
// cpp_builder.object(format!("{carb_app_path}/extsPhysics/omni.usd.schema.physx/pxr/PhysxSchema/_physxSchema.so"));
