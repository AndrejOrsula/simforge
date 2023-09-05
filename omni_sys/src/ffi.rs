//! Raw FFI bindings (`bindgen` and `autocxx`).
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use autocxx::prelude::*;
use cpp::cpp;

cpp! {{
    #include "omni_sys/omni.h"

    // Declare this compilation unit as carbonite language bindings
    // Underneath, CARB_GLOBALS macro is also expanded (required)
    CARB_BINDINGS("rust");
}}

#[allow(dead_code)]
pub mod ffi_bindgen {
    pub use root::*;
    include!(concat!(env!("OUT_DIR"), "/bindgen.rs"));

    use cxx::kind::*;
    macro_rules! impl_cxx_extern_type {
        {$(($kind:ty, $type_rs:ty, $type_cxx:expr)),*$(,)?} => {
            $(
                unsafe impl cxx::ExternType for $type_rs {
                    type Id = cxx::type_id!($type_cxx);
                    type Kind = $kind;
                }
            )*
        };
    }
    impl_cxx_extern_type! {
        (Trivial, carb::PluginLoadingDesc, "carb::PluginLoadingDesc"),
        (Trivial, omni::kit::AppDesc, "omni::kit::AppDesc"),
        (Trivial, omni::kit::PlatformInfo, "omni::kit::PlatformInfo"),
        (Trivial, omni::kit::RunLoop, "omni::kit::RunLoop"),
    }
}

pub use ffi_cxx::*;
include_cpp! {
    #include "omni_sys/omni.h"

    // Generate unsafe bindings in `ffi_cxx` module
    name!(ffi_cxx)
    safety!(unsafe)

    // Declare types from `ffi_bindgen` module (autocxx cannot generate these)
    extern_cpp_type!("carb::PluginLoadingDesc", crate::ffi::ffi_bindgen::carb::PluginLoadingDesc)

    extern_cpp_type!("omni::kit::AppDesc", crate::ffi::ffi_bindgen::omni::kit::AppDesc)
    extern_cpp_type!("omni::kit::PlatformInfo", crate::ffi::ffi_bindgen::omni::kit::PlatformInfo)
    extern_cpp_type!("omni::kit::RunLoop", crate::ffi::ffi_bindgen::omni::kit::RunLoop)

    // Generate cxx bindings
    generate!("carb::Framework")
    generate!("carb::getFramework")

    generate!("omni::kit::getDefaultViewportWindow")
    generate!("omni::kit::IApp")
    generate!("omni::kit::IAppScripting")
    generate!("omni::kit::IViewport")
    generate!("omni::kit::IViewportWindow")

    generate!("omni::usd::UsdContext")
    generate_pod!("omni::usd::UsdManager")
    block!("omni::usd::hydra::IViewOverrideBase")
}
