use crate::ffi::*;
use cpp::cpp;
use cxx::{let_cxx_string, CxxString};
use openusd::pxr;
use std::{ffi::CString, mem::ManuallyDrop, pin::Pin};

impl omni::usd::UsdContext {
    pub fn get_default() -> Pin<Box<Self>> {
        omni::usd::UsdManager::get_context()
    }

    pub fn get_named(name: &str) -> Pin<Box<Self>> {
        omni::usd::UsdManager::get_context_named(name)
    }

    pub fn get_stage(&self) -> pxr::usd::Stage {
        unsafe {
            cpp!([self as "const omni::usd::UsdContext *"]
                -> pxr::usd::Stage as "const pxr::UsdStageRefPtr" {
                return self->getStage();
            })
        }
    }
}
