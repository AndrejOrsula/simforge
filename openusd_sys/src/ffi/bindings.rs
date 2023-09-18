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
    extern_cpp_type!("pxrInternal_v0_23::UsdStageRefPtr", crate::ffi::pxr::usd::stage::UsdStageRefPtr)
    extern_cpp_type!("pxrInternal_v0_23::UsdStageWeakPtr", crate::ffi::pxr::usd::stage::UsdStageWeakPtr)
    extern_cpp_type!("pxrInternal_v0_23::SdfLayerRefPtr", crate::ffi::pxr::sdf::layer::SdfLayerRefPtr)
    extern_cpp_type!("pxrInternal_v0_23::SdfLayerHandle", crate::ffi::pxr::sdf::layer::SdfLayerHandle)

    extern_cpp_type!("pxrInternal_v0_23::UsdStageCacheContext", crate::ffi::pxr::usd::stage_cache_context::UsdStageCacheContext)

    // Generate cxx bindings
    generate!("pxrInternal_v0_23::SdfFileFormat")
    generate!("pxrInternal_v0_23::SdfLayer")
    generate!("pxrInternal_v0_23::SdfPath")
    generate!("pxrInternal_v0_23::TfToken")
    generate!("pxrInternal_v0_23::UsdAttribute")
    generate!("pxrInternal_v0_23::UsdGeomXform")
    generate!("pxrInternal_v0_23::UsdInherits")
    generate!("pxrInternal_v0_23::UsdPrim")
    generate!("pxrInternal_v0_23::UsdPrimRange_iterator")
    generate!("pxrInternal_v0_23::UsdPrimRange")
    generate_pod!("pxrInternal_v0_23::Usd_PrimFlagsPredicate")
    generate!("pxrInternal_v0_23::UsdProperty")
    generate!("pxrInternal_v0_23::UsdReferences")
    generate!("pxrInternal_v0_23::UsdRelationship")
    generate!("pxrInternal_v0_23::UsdStage")
    generate!("pxrInternal_v0_23::UsdStageCache")
    generate!("pxrInternal_v0_23::UsdUtilsStageCache")
    generate!("pxrInternal_v0_23::UsdVariantSets")

    // Specify & rename concrete types
    concrete!("pxrInternal_v0_23::TfWeakPtr<pxrInternal_v0_23::UsdStage>", UsdStageWeakPtr_AutocxxConcrete)
}
