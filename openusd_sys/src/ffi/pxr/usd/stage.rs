use crate::{
    macros::{impl_extern_type, impl_pinned_as_deref_mut, impl_vector_element},
    pxr,
};
use cpp::{cpp, cpp_class};
use std::{
    ops::{Deref, DerefMut},
    pin::Pin,
};

cpp_class!(
    pub unsafe struct UsdStageRefPtr as "pxr::UsdStageRefPtr"
);
cpp_class!(
    pub unsafe struct UsdStageWeakPtr as "pxr::UsdStageWeakPtr"
);

impl_extern_type! {
    [Opaque]
    pxr::UsdStageRefPtr = "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr"
    pxr::UsdStageWeakPtr = "pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr"
}

impl_vector_element!(
    [Opaque]
    "pxrInternal_v0_22__pxrReserved__$UsdStageRefPtr",
    "UsdStageRefPtr",
    pxr::UsdStageRefPtr
);

impl_vector_element!(
    [Opaque]
    "pxrInternal_v0_22__pxrReserved__$UsdStageWeakPtr",
    "UsdStageWeakPtr",
    pxr::UsdStageWeakPtr
);

impl_pinned_as_deref_mut![
    pxr::UsdStageRefPtr => pxr::UsdStage,
    pxr::UsdStageWeakPtr => pxr::UsdStage,
];

impl Deref for pxr::UsdStageRefPtr {
    type Target = pxr::UsdStage;

    fn deref(&self) -> &Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "const pxr::UsdStageRefPtr *"] -> *const pxr::UsdStage as "const pxr::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &*stage_ptr }
    }
}

impl DerefMut for pxr::UsdStageRefPtr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "pxr::UsdStageRefPtr *"] -> *mut pxr::UsdStage as "pxr::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *stage_ptr }
    }
}

// TODO: TfRefPtr is wrong here, it should be TfWeakPtr but it causes C++ errors (most likely the difference in size of raw pointer and fat pointer)
impl Deref for pxr::UsdStageWeakPtr {
    type Target = pxr::UsdStage;

    fn deref(&self) -> &Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "const pxr::UsdStageWeakPtr *"] -> *const pxr::UsdStage as "const pxr::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &*stage_ptr }
    }
}

impl DerefMut for pxr::UsdStageWeakPtr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "pxr::UsdStageWeakPtr *"] -> *mut pxr::UsdStage as "pxr::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *stage_ptr }
    }
}

impl From<&pxr::UsdStageWeakPtr> for Pin<Box<pxr::UsdStageRefPtr>> {
    fn from(value: &pxr::UsdStageWeakPtr) -> Self {
        let stage_ptr = unsafe {
            cpp!([value as "const pxr::UsdStageWeakPtr *"] -> pxr::UsdStageRefPtr as "pxr::UsdStageRefPtr" {
                return pxr::UsdStageRefPtr(*value);
            })
        };
        Box::pin(stage_ptr)
    }
}

impl From<&pxr::UsdStageRefPtr> for Pin<Box<pxr::UsdStageWeakPtr>> {
    fn from(value: &pxr::UsdStageRefPtr) -> Self {
        let stage_ptr = unsafe {
            cpp!([value as "const pxr::UsdStageRefPtr *"] -> pxr::UsdStageWeakPtr as "pxr::UsdStageWeakPtr" {
                return pxr::UsdStageWeakPtr(*value);
            })
        };
        Box::pin(stage_ptr)
    }
}
