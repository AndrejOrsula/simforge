//! Run omni-sys tests.

#[cfg(test)]
mod tests {
    #![allow(unused_imports)]
    use autocxx::prelude::*;
    use cpp::cpp;
    use omni_sys::*;

    #[test]
    fn test_isaac_sim_app() {
        let kit_sdk_path = std::env::var("CARB_APP_PATH").unwrap();

        // # Load omniverse application plugins
        // Python: self._framework = carb.get_framework()
        // Python: self._framework.load_plugins(
        // Python:     loaded_file_wildcards=["omni.kit.app.plugin"],
        // Python:     search_paths=[os.path.abspath(f"{os.environ["CARB_APP_PATH"]}/kernel/plugins")],
        // Python: )
        let framework = ffi::carb::getFramework();
        assert!(!framework.is_null());
        let mut framework =
            std::mem::ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(framework) }));
        let mut desc = ffi::carb::PluginLoadingDesc::default();
        // Set search paths (same as above)
        let search_paths =
            vec![std::ffi::CString::new(format!("{kit_sdk_path}/kernel/plugins")).unwrap()];
        desc.searchPathCount = search_paths.len();
        let mut search_paths = search_paths
            .into_iter()
            .map(|s| s.into_raw())
            .collect::<Vec<_>>();
        let search_paths_ptr = search_paths.as_mut_ptr();
        std::mem::forget(search_paths);
        desc.searchPaths = search_paths_ptr as *const *const _;

        framework.as_mut().loadPlugins(&mut desc);

        // // Set loaded file wildcards (array of cstrings)
        // let loaded_file_wildcards = vec![std::ffi::CString::new("omni.kit.app.plugin").unwrap()];
        // desc.loadedFileWildcardCount = loaded_file_wildcards.len();
        // let mut loaded_file_wildcards = loaded_file_wildcards
        //     .into_iter()
        //     .map(|s| s.into_raw())
        //     .collect::<Vec<_>>();
        // let loaded_file_wildcards_ptr = loaded_file_wildcards.as_mut_ptr();
        // std::mem::forget(loaded_file_wildcards);
        // desc.loadedFileWildcards = loaded_file_wildcards_ptr as *const *const _;
        // framework.as_mut().loadPlugins(&mut desc);

        // # Get Omniverse application
        // Python:  self._app = omni.kit.app.get_app()
        // Python:  self._start_app()
        let mut app = ffi::omni::kit::IApp::acquire_interface().unwrap();

        let mut app_desc_args = std::collections::HashMap::new();
        app_desc_args.insert("/app/tokens/exe-path", format!("{kit_sdk_path}"));
        app_desc_args.insert(
            "/persistent/app/viewport/displayOptions",
            "3094".to_string(),
        );
        app_desc_args.insert("/rtx/materialDb/syncLoads", "True".to_string());
        app_desc_args.insert("/rtx/hydra/materialSyncLoads", "True".to_string());
        app_desc_args.insert("/omni.kit.plugin/syncUsdLoads", "True".to_string());
        app_desc_args.insert("/app/renderer/resolution/width", "1280".to_string());
        app_desc_args.insert("/app/renderer/resolution/height", "720".to_string());
        app_desc_args.insert("/app/window/width", "1440".to_string());
        app_desc_args.insert("/app/window/height", "900".to_string());
        app_desc_args.insert("/renderer/multiGpu/enabled", "True".to_string());
        app_desc_args.insert("/app/fastShutdown", "True".to_string());
        app_desc_args.insert("ext-folder", format!("{kit_sdk_path}/exts"));
        app_desc_args.insert("ext-folder", format!("{kit_sdk_path}/apps"));

        let app_desc = ffi::omni::kit::AppDesc::new(
            "rust",
            // &"/root/isaac_sim",
            &format!("{kit_sdk_path}"),
            // &"/root/isaac_sim/apps/omni.isaac.sim.kit",
            &format!("{kit_sdk_path}/apps/omni.app.full.kit"),
            app_desc_args,
        )
        .unwrap();

        app.as_mut().startup(&app_desc);
    }
}
