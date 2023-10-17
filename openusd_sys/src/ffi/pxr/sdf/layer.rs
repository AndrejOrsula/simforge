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
    pub unsafe struct SdfLayerRefPtr as "pxr::SdfLayerRefPtr"
);
cpp_class!(
    pub unsafe struct SdfLayerHandle as "pxr::SdfLayerHandle"
);

impl_extern_type! {
    [Opaque]
    pxr::SdfLayerRefPtr = "pxrInternal_v0_22__pxrReserved__::SdfLayerRefPtr"
    pxr::SdfLayerHandle = "pxrInternal_v0_22__pxrReserved__::SdfLayerHandle"
}

impl_vector_element!(
    [Opaque]
    "pxrInternal_v0_22__pxrReserved__$SdfLayerRefPtr",
    "SdfLayerRefPtr",
    pxr::SdfLayerRefPtr
);

impl_vector_element!(
    [Opaque]
    "pxrInternal_v0_22__pxrReserved__$SdfLayerHandle",
    "SdfLayerHandle",
    pxr::SdfLayerHandle
);

impl_pinned_as_deref_mut![
    pxr::SdfLayerRefPtr => pxr::SdfLayer,
    pxr::SdfLayerHandle => pxr::SdfLayer,
];

impl Deref for pxr::SdfLayerRefPtr {
    type Target = pxr::SdfLayer;

    fn deref(&self) -> &Self::Target {
        let layer_ptr = unsafe {
            cpp!([self as "const pxr::SdfLayerRefPtr *"] -> *const pxr::SdfLayer as "const pxr::SdfLayerRefPtr" {
                return *self;
            })
        };
        unsafe { &*layer_ptr }
    }
}

impl DerefMut for pxr::SdfLayerRefPtr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let layer_ptr = unsafe {
            cpp!([self as "pxr::SdfLayerRefPtr *"] -> *mut pxr::SdfLayer as "pxr::SdfLayerRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *layer_ptr }
    }
}

// TODO: TfRefPtr is wrong here, it should be TfWeakPtr but it causes C++ errors (most likely the difference in size of raw pointer and fat pointer)
impl Deref for pxr::SdfLayerHandle {
    type Target = pxr::SdfLayer;

    fn deref(&self) -> &Self::Target {
        let layer_ptr = unsafe {
            cpp!([self as "const pxr::SdfLayerHandle *"] -> *const pxr::SdfLayer as "const pxr::SdfLayerRefPtr" {
                return *self;
            })
        };
        unsafe { &*layer_ptr }
    }
}

impl DerefMut for pxr::SdfLayerHandle {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let layer_ptr = unsafe {
            cpp!([self as "pxr::SdfLayerHandle *"] -> *mut pxr::SdfLayer as "pxr::SdfLayerRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *layer_ptr }
    }
}

impl From<&pxr::SdfLayerHandle> for Pin<Box<pxr::SdfLayerRefPtr>> {
    fn from(value: &pxr::SdfLayerHandle) -> Self {
        let layer_ptr = unsafe {
            cpp!([value as "const pxr::SdfLayerHandle *"] -> pxr::SdfLayerRefPtr as "pxr::SdfLayerRefPtr" {
                return pxr::SdfLayerRefPtr(*value);
            })
        };
        Box::pin(layer_ptr)
    }
}

impl From<&pxr::SdfLayerRefPtr> for Pin<Box<pxr::SdfLayerHandle>> {
    fn from(value: &pxr::SdfLayerRefPtr) -> Self {
        let layer_ptr = unsafe {
            cpp!([value as "const pxr::SdfLayerRefPtr *"] -> pxr::SdfLayerHandle as "pxr::SdfLayerHandle" {
                return pxr::SdfLayerHandle(*value);
            })
        };
        Box::pin(layer_ptr)
    }
}
