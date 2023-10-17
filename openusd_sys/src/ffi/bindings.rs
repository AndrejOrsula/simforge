//! Raw FFI bindings from `bindgen` and `autocxx`.
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use autocxx::prelude::*;
pub use ffi_autocxx::*;

cpp::cpp! {{
    #include "openusd_sys/pxr.h"
}}

include_cpp! {
    #include "openusd_sys/pxr.h"

    // Generate unsafe bindings in `ffi_autocxx` module
    name!(ffi_autocxx)
    safety!(unsafe)

    // Declare external types from `ffi_bindgen` module (autocxx cannot generate these as of now)
    extern_cpp_type!("pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr", crate::ffi::pxr::usd::stage::UsdStageRefPtr)
    extern_cpp_type!("pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr", crate::ffi::pxr::usd::stage::UsdStageWeakPtr)
    extern_cpp_type!("pxrInternal_v0_22__pxrReserved__::SdfLayerRefPtr", crate::ffi::pxr::sdf::layer::SdfLayerRefPtr)
    extern_cpp_type!("pxrInternal_v0_22__pxrReserved__::SdfLayerHandle", crate::ffi::pxr::sdf::layer::SdfLayerHandle)

    extern_cpp_type!("pxrInternal_v0_22__pxrReserved__::UsdStageCacheContext", crate::ffi::pxr::usd::stage_cache_context::UsdStageCacheContext)

    // Generate cxx bindings
    generate!("pxrInternal_v0_22__pxrReserved__::SdfFileFormat")
    generate!("pxrInternal_v0_22__pxrReserved__::SdfLayer")
    generate!("pxrInternal_v0_22__pxrReserved__::SdfPath")
    generate!("pxrInternal_v0_22__pxrReserved__::TfToken")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdAttribute")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdGeomXform")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdInherits")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdPrim")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdPrimRange_iterator")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdPrimRange")
    generate_pod!("pxrInternal_v0_22__pxrReserved__::Usd_PrimFlagsPredicate")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdProperty")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdReferences")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdRelationship")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdStage")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdStageCache")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdUtilsStageCache")
    generate!("pxrInternal_v0_22__pxrReserved__::UsdVariantSets")

    // Specify & rename concrete types
    concrete!("pxrInternal_v0_22__pxrReserved__::TfWeakPtr<pxrInternal_v0_22__pxrReserved__::UsdStage>", UsdStageWeakPtr_AutocxxConcrete)
}
