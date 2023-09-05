use crate::ffi::*;
use autocxx::c_long;
use cpp::cpp;
use cxx::{let_cxx_string, CxxString};
use openusd::pxr;
use std::{ffi::CString, mem::ManuallyDrop, pin::Pin};

impl omni::usd::UsdManager {
    pub fn get_context() -> Pin<Box<omni::usd::UsdContext>> {
        omni::usd::UsdManager::get_context_named("")
    }

    pub fn get_context_named(name: &str) -> Pin<Box<omni::usd::UsdContext>> {
        // let_cxx_string!(s = name);
        // let context_ptr = omni::usd::UsdManager::getContext(&s);
        // debug_assert!(!context_ptr.is_null());
        // Box::into_pin(unsafe { Box::from_raw(context_ptr) })

        // let name = std::ffi::CString::new(name).unwrap();
        // let name_ptr = name.as_ptr() as *const std::os::raw::c_char;
        // let context_ptr = unsafe {
        //     cpp!([name_ptr as "const char *"] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
        //         return omni::usd::UsdManager::getContext(std::string(name_ptr));
        //     })
        // };
        // Box::into_pin(unsafe { Box::from_raw(context_ptr) })

        let name = std::ffi::CString::new(name).unwrap();
        let name_ptr = name.as_ptr() as *const std::os::raw::c_char;
        let context_ptr = unsafe {
            cpp!([name_ptr as "const char *"] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
                return omni::usd::UsdManager::getContext(std::string(name_ptr));
            })
        };
        let mut context = Box::into_pin(unsafe { Box::from_raw(context_ptr) });
        context

        // let val = autocxx::c_long(0);
        // let context_ptr = omni::usd::UsdManager::getContextFromStageId(val);
        // debug_assert!(!context_ptr.is_null());
        // Box::into_pin(unsafe { Box::from_raw(context_ptr) })

        // let context_ptr = unsafe {
        //     cpp!([]
        //         -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
        //         return omni::usd::UsdManager::getContextFromStageId(0);
        //     })
        // };
        // Box::into_pin(unsafe { Box::from_raw(context_ptr) })

        // unsafe {
        //     cpp!([]
        //         -> () as "void" {
        //         return omni::usd::UsdManager::shutdownUsd();
        //     })
        // }
    }
}
