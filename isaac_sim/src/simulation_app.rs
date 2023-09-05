use crate::result::Result;
use derive_more::{Deref, DerefMut};
use omni_sys::{carb, omni, utils::carb_app_path};

#[repr(transparent)]
#[derive(Deref, DerefMut)]
pub struct SimulationApp {
    app: std::pin::Pin<Box<omni::kit::IApp>>,
}

impl SimulationApp {
    pub fn new(launch_config: &omni::kit::AppDesc) -> Result<Self> {
        // Load the plugin
        let mut framework = carb::Framework::get();
        framework.as_mut().loadPlugins(
            &carb::PluginLoadingDesc::builder()
                .add_loaded_file_wildcard("omni.kit.app.plugin")
                .add_search_path(&format!("{}/kernel/plugins", carb_app_path().display()))
                .build(),
        );

        // Acquire the application interface
        let app = if let Ok(app) = omni::kit::IApp::acquire_existing_interface() {
            app
        } else {
            omni::kit::IApp::acquire_interface()?
        };

        // Shadow as a safe wrapper
        let mut app = SimulationApp { app };

        // Start the application
        app.as_mut().startup(launch_config);

        // Wait until the application is ready
        while app.as_mut().isRunning() {
            if app.as_mut().isAppReady() {
                break;
            }
            app.update();
        }

        // Create a new stage

        Ok(app)
    }

    pub fn load() -> Result<Self> {
        todo!()
    }

    #[inline(always)]
    pub fn update(&mut self) {
        self.as_mut().update()
    }

    #[inline(always)]
    pub fn run(&mut self) {
        while self.is_running() {
            self.update();
        }
    }

    #[inline(always)]
    pub fn is_running(&mut self) -> bool {
        self.as_mut().isRunning()
    }

    pub fn log(&mut self, message: &str) {
        unsafe {
            self.as_mut()
                .printAndLog(std::ffi::CString::new(message).unwrap().into_raw())
        }
    }
}

impl Drop for SimulationApp {
    fn drop(&mut self) {
        self.as_mut().shutdown();
    }
}
