//! Further definitions of structs from the C++ API.
#![allow(non_upper_case_globals)]

use crate::{ffi::*, result::Result, IsaacSimSysError};
use cpp::cpp;
use std::{collections::HashMap, ffi::CString, path::Path, pin::Pin};

impl Default for carb::PluginLoadingDesc {
    fn default() -> Self {
        unsafe {
            cpp!([] -> carb::PluginLoadingDesc as "carb::PluginLoadingDesc" {
                return carb::PluginLoadingDesc::getDefault();
            })
        }
    }
}

impl omni::kit::AppDesc {
    pub fn new(
        carb_app_name: &str,
        carb_app_path: impl AsRef<Path>,
        experience_path: impl AsRef<Path>,
        args: HashMap<impl std::fmt::Display, impl std::fmt::Display>,
    ) -> Result<Self> {
        let carb_app_name = CString::new(carb_app_name).unwrap();
        let carb_app_name_ptr = carb_app_name.into_raw();

        let carb_app_path = carb_app_path.as_ref();
        if !carb_app_path.is_dir() {
            return Err(IsaacSimSysError::ValueError(format!(
                "Carb app path is not a valid directory: {}",
                carb_app_path.display()
            )));
        }
        let carb_app_path = CString::new(carb_app_path.to_str().unwrap()).unwrap();
        let carb_app_path_ptr = carb_app_path.into_raw();

        let experience_path = experience_path.as_ref();
        if !experience_path.is_file() {
            return Err(IsaacSimSysError::ValueError(format!(
                "Experience path is not a valid file: {}",
                experience_path.display()
            )));
        }
        let experience_path = CString::new(experience_path.to_str().unwrap()).unwrap();

        let current_exe = std::env::current_exe().unwrap_or_default();
        let current_exe = CString::new(current_exe.to_str().unwrap()).unwrap();

        let argv = vec![
            current_exe,
            experience_path,
            CString::new("--allow-root").unwrap(),
            CString::new("--portable").unwrap(),
        ];
        // Format other_argv as --hashmap.key=hashmap.value
        let other_argv = args
            .iter()
            .map(|(k, v)| CString::new(format!("--{}={}", k, v)).unwrap())
            .collect::<Vec<_>>();

        let mut argv = argv
            .into_iter()
            .chain(other_argv.into_iter())
            .map(|s| s.into_raw())
            .collect::<Vec<_>>();
        let argc = argv.len();
        let argv_ptr = argv.as_mut_ptr();
        std::mem::forget(argv);

        Ok(Self {
            carbAppName: carb_app_name_ptr,
            carbAppPath: carb_app_path_ptr,
            argc: argc.try_into().unwrap(),
            argv: argv_ptr,
        })
    }
}

impl omni::kit::IApp {
    pub fn acquire_interface() -> Result<Pin<Box<Self>>> {
        let app_ptr = unsafe {
            cpp!( [] -> *mut omni::kit::IApp as "omni::kit::IApp*" {
                return carb::getFramework()->tryAcquireInterface<omni::kit::IApp>();
            })
        };
        if app_ptr.is_null() {
            return Err(IsaacSimSysError::InitializationError(
                "Failed to acquire IApp interface. Is `omni.kit.app.plugin` loaded?".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }

    pub fn acquire_interface1(plugin_name: &str) -> Result<Pin<Box<Self>>> {
        let plugin_name = CString::new(plugin_name).unwrap();
        let plugin_name_ptr = plugin_name.into_raw();

        let app_ptr = unsafe {
            cpp!( [plugin_name_ptr as "const char*"] -> *mut omni::kit::IApp as "omni::kit::IApp*" {
                return carb::getFramework()->tryAcquireInterface<omni::kit::IApp>(plugin_name_ptr);
            })
        };
        if app_ptr.is_null() {
            return Err(IsaacSimSysError::InitializationError(
                "Failed to acquire IApp interface. Is `omni.kit.app.plugin` loaded?".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }

    pub fn acquire_existing_interface() -> Result<Pin<Box<Self>>> {
        let app_ptr = unsafe {
            cpp!( [] -> *mut omni::kit::IApp as "omni::kit::IApp*" {
                return carb::getFramework()->tryAcquireExistingInterface<omni::kit::IApp>();
            })
        };
        if app_ptr.is_null() {
            return Err(IsaacSimSysError::InitializationError(
                "Failed to acquire IApp interface. Is `omni.kit.app.plugin` loaded?".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }

    pub fn acquire_existing_interface1(plugin_name: &str) -> Result<Pin<Box<Self>>> {
        let plugin_name = CString::new(plugin_name).unwrap();
        let plugin_name_ptr = plugin_name.into_raw();

        let app_ptr = unsafe {
            cpp!( [plugin_name_ptr as "const char*"] -> *mut omni::kit::IApp as "omni::kit::IApp*" {
                return carb::getFramework()->tryAcquireExistingInterface<omni::kit::IApp>(plugin_name_ptr);
            })
        };
        if app_ptr.is_null() {
            return Err(IsaacSimSysError::InitializationError(
                "Failed to acquire IApp interface. Is `omni.kit.app.plugin` loaded?".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }

    pub fn acquire_interface_from_library(
        library_path: impl AsRef<Path>,
    ) -> Result<Pin<Box<Self>>> {
        let library_path = library_path.as_ref();
        if !library_path.is_file() {
            return Err(IsaacSimSysError::ValueError(format!(
                "Library path is not a valid file: {}",
                library_path.display()
            )));
        }
        let library_path = CString::new(library_path.to_str().unwrap()).unwrap();
        let library_path_ptr = library_path.into_raw();

        let app_ptr = unsafe {
            cpp!( [library_path_ptr as "const char*"] -> *mut omni::kit::IApp as "omni::kit::IApp*" {
                return carb::getFramework()->tryAcquireInterfaceFromLibrary<omni::kit::IApp>(library_path_ptr);
            })
        };
        if app_ptr.is_null() {
            return Err(IsaacSimSysError::InitializationError(
                "Failed to acquire IApp interface.".to_string(),
            ));
        }
        Ok(Box::into_pin(unsafe { Box::from_raw(app_ptr) }))
    }
}
