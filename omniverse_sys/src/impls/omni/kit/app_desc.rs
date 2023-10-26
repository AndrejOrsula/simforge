use crate::{carb_app_path, omni, result::Result, OmniverseSysError};
use builder_derive_more::IntoBuilder;
use derive_builder::Builder;
use once_cell::sync::Lazy;
use std::{
    collections::HashMap,
    env,
    ffi::CString,
    path::{Path, PathBuf},
};

impl omni::kit::AppDesc {
    pub fn builder() -> AppDescBuilder {
        AppDescBuilder::default()
    }

    pub fn kit_args_builder() -> KitArgsBuilder {
        KitArgsBuilder::default()
    }
}

#[derive(Debug, Clone)]
pub struct AppDescBuilder {
    carb_app_name: String,
    carb_app_path: PathBuf,
    experience: PathBuf,
    kit_args: KitArgs,
    config: HashMap<String, String>,
}

impl Default for AppDescBuilder {
    fn default() -> Self {
        let carb_app_path = carb_app_path();
        Self {
            carb_app_name: env::current_exe()
                .unwrap_or_default()
                .file_name()
                .unwrap_or_default()
                .to_str()
                .unwrap_or_default()
                .to_string(),
            carb_app_path: carb_app_path.clone(),
            experience: carb_app_path.join("apps").join("omni.app.full.kit"),
            kit_args: KitArgs::default(),
            config: DEFAULT_OPTIONS.clone(),
        }
    }
}

static DEFAULT_OPTIONS: Lazy<HashMap<String, String>> = Lazy::new(|| {
    let mut m: HashMap<String, String> = HashMap::with_capacity(12);

    // hardware
    m.insert(
        "/renderer/multiGpu/autoEnable".to_string(),
        true.to_string(),
    );
    m.insert("/physics/cudaDevice".to_string(), 0.to_string());

    // sync_loads
    let sync_loads = true;
    m.insert(
        "/omni.kit.plugin/syncUsdLoads".to_string(),
        sync_loads.to_string(),
    );
    m.insert(
        "/rtx/materialDb/syncLoads".to_string(),
        sync_loads.to_string(),
    );
    m.insert(
        "/rtx/hydra/materialSyncLoads".to_string(),
        sync_loads.to_string(),
    );
    // App
    let carb_app_path = carb_app_path().display().to_string();
    m.insert("/app/tokens/exe-path".to_string(), carb_app_path);
    m.insert("/app/fastShutdown".to_string(), true.to_string());
    m.insert(
        "/persistent/app/viewport/displayOptions".to_string(),
        3094.to_string(), // 3286.to_string(),
    );
    // Resolution
    m.insert(
        "/app/renderer/resolution/width".to_string(),
        1280.to_string(),
    );
    m.insert(
        "/app/renderer/resolution/height".to_string(),
        720.to_string(),
    );
    m.insert("/app/window/width".to_string(), 1440.to_string());
    m.insert("/app/window/height".to_string(), 900.to_string());

    m.shrink_to_fit();

    m
});

impl AppDescBuilder {
    pub fn build(&self) -> Result<omni::kit::AppDesc> {
        if !self.carb_app_path.is_dir() {
            return Err(OmniverseSysError::ValueError(format!(
                "Carbonite path is not a valid directory: {}",
                self.carb_app_path.display()
            )));
        }
        if !self.experience.is_file() {
            return Err(OmniverseSysError::ValueError(format!(
                "Experience path is not a valid file: {}",
                self.experience.display()
            )));
        }

        let carb_app_name_ptr = CString::new(self.carb_app_name.clone()).unwrap().into_raw();
        let carb_app_path_ptr = CString::new(self.carb_app_path.to_str().unwrap())
            .unwrap()
            .into_raw();

        // let current_exe = env::current_exe().unwrap_or_default().display().to_string();
        let experience = self.experience.display().to_string();

        // Construct args
        let args1 = vec![
            self.carb_app_path.join("kit").display().to_string(),
            experience,
        ];
        let args2 = self.kit_args.clone().into_args();
        let args3 = self
            .config
            .clone()
            .into_iter()
            .map(|(k, v)| format!("--{}={}", k, v))
            .collect::<Vec<_>>();

        // Convert to argv + argc
        let mut argv = args1
            .into_iter()
            .map(|s| CString::new(s).unwrap().into_raw())
            .chain(
                args2
                    .into_iter()
                    .map(|s| CString::new(s).unwrap().into_raw()),
            )
            .chain(
                args3
                    .into_iter()
                    .map(|s| CString::new(s).unwrap().into_raw()),
            )
            .collect::<Vec<_>>();
        let argc = argv.len().try_into().unwrap();
        let argv_ptr = argv.as_mut_ptr();
        std::mem::forget(argv);

        Ok(omni::kit::AppDesc {
            carbAppName: carb_app_name_ptr,
            carbAppPath: carb_app_path_ptr,
            argc: argc,
            argv: argv_ptr,
        })
    }

    pub fn carb_app_name(&mut self, carb_app_name: &str) -> &mut Self {
        self.carb_app_name = carb_app_name.to_string();
        self
    }

    pub fn carb_app_path(&mut self, carb_app_path: impl AsRef<Path>) -> &mut Self {
        self.carb_app_path = carb_app_path.as_ref().to_path_buf();
        self
    }

    pub fn experience(&mut self, experience: impl AsRef<Path>) -> &mut Self {
        self.experience = experience.as_ref().to_path_buf();
        self
    }

    pub fn kit_args(&mut self, kit_args: KitArgs) -> &mut Self {
        self.kit_args = kit_args;
        self
    }

    pub fn insert_option(&mut self, key: &str, value: &str) -> &mut Self {
        self.config.insert(key.to_string(), value.to_string());
        self
    }

    pub fn clear_options(&mut self) -> &mut Self {
        self.config.clear();
        self
    }

    pub fn default_options(&mut self) -> &mut Self {
        self.config = DEFAULT_OPTIONS.clone();
        self
    }
}

#[derive(Debug, Clone, Builder, IntoBuilder)]
#[builder(default, build_fn(error = "OmniverseSysError"))]
pub struct KitArgs {
    allow_root: bool,
    clear_cache: bool,
    clear_data: bool,
    disable_ext_startup: bool,
    enable_exts: Vec<String>,
    ext_folders: Vec<PathBuf>,
    ext_paths: Vec<PathBuf>,
    headless: bool,
    merge_config: Vec<PathBuf>,
    portable_root: Option<PathBuf>,
    portable: bool,
    reset_user: bool,
    verbose: bool,
    wait_debugger: bool,
}

impl Default for KitArgs {
    fn default() -> Self {
        let carb_app_path = carb_app_path();

        Self {
            allow_root: false,
            clear_cache: false,
            clear_data: false,
            disable_ext_startup: false,
            enable_exts: Vec::default(),
            // ext_folders: vec![carb_app_path.join("exts"), carb_app_path.join("apps")],
            ext_folders: vec![
                // For Carbonite
                carb_app_path.join("exts"),
                carb_app_path.join("apps"),
                // For Isaac Sim
                // TODO: move to isaac_sim crate
                carb_app_path.parent().unwrap().join("exts"),
                carb_app_path.parent().unwrap().join("apps"),
            ],
            ext_paths: Vec::default(),
            headless: false,
            merge_config: Vec::default(),
            portable_root: None,
            portable: false,
            reset_user: false,
            verbose: false,
            wait_debugger: false,
        }
    }
}

impl KitArgs {
    fn into_args(self) -> Vec<String> {
        let mut vec = Vec::with_capacity(8 + 2 * self.enable_exts.len());
        if self.allow_root {
            vec.push("--allow-root".to_string());
        }
        if self.clear_cache {
            vec.push("--clear-cache".to_string());
        }
        if self.clear_data {
            vec.push("--clear-data".to_string());
        }
        if self.disable_ext_startup {
            vec.push("--disable-ext-startup".to_string());
        }
        for ext in self.enable_exts {
            vec.push("--enable".to_string());
            vec.push(ext);
        }
        for ext in self.ext_folders {
            vec.push("--ext-folder".to_string());
            vec.push(ext.display().to_string());
        }
        for ext in self.ext_paths {
            vec.push("--ext-path".to_string());
            vec.push(ext.display().to_string());
        }
        if self.headless {
            vec.push("--no-window".to_string());
        }
        for ext in self.merge_config {
            vec.push(format!("--merge-config={}", ext.display()));
        }
        if let Some(portable_root) = self.portable_root {
            vec.push("--portable-root".to_string());
            vec.push(portable_root.display().to_string());
        }
        if self.portable {
            vec.push("--portable".to_string());
        }
        if self.reset_user {
            vec.push("--reset-user".to_string());
        }
        if self.verbose {
            vec.push("--verbose".to_string());
        }
        if self.wait_debugger {
            vec.push("--wait-debugger".to_string());
        }
        vec.shrink_to_fit();
        vec
    }
}
