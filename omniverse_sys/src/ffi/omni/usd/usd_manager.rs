use crate::omni;
use cpp::cpp;
use openusd::pxr;
use std::{mem::ManuallyDrop, pin::Pin};

impl omni::usd::UsdManager {
    pub fn get_context_default() -> ManuallyDrop<Pin<Box<omni::usd::UsdContext>>> {
        let context = unsafe {
            cpp!([] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
                return omni::usd::UsdManager::getContext();
            })
        };
        ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(context) }))
    }

    pub fn create_context_default() -> ManuallyDrop<Pin<Box<omni::usd::UsdContext>>> {
        let context = unsafe {
            cpp!([] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
                return omni::usd::UsdManager::createContext();
            })
        };
        ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(context) }))
    }

    pub fn get_context(name: &str) -> ManuallyDrop<Pin<Box<omni::usd::UsdContext>>> {
        let name_cstring = std::ffi::CString::new(name).unwrap();
        let name_ptr = ManuallyDrop::new(name_cstring.into_raw());

        let context = unsafe {
            cpp!([name_ptr as "const char *"] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
                return omni::usd::UsdManager::getContext(std::string(name_ptr));
            })
        };
        ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(context) }))
    }

    pub fn get_context_from_stage_id(
        stage_id: &pxr::UsdStageCache_Id,
    ) -> ManuallyDrop<Pin<Box<omni::usd::UsdContext>>> {
        let context = unsafe {
            cpp!([stage_id as "const pxrInternal_v0_22__pxrReserved__::UsdStageCache::Id *"] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
                return omni::usd::UsdManager::getContextFromStageId(stage_id->ToLongInt());
            })
        };

        ManuallyDrop::new(Box::into_pin(unsafe { Box::from_raw(context) }))
    }
}
