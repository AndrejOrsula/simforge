use crate::{
    macros::{impl_extern_type, impl_pinned_deref_mut, impl_vector_element},
    pxr,
};
use cpp::{cpp, cpp_class};
use std::{
    ops::{Deref, DerefMut},
    pin::Pin,
};

cpp_class!(
    pub unsafe struct UsdStageRefPtr as "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr"
);
cpp_class!(
    pub unsafe struct UsdStageWeakPtr as "pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr"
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

impl_pinned_deref_mut![
    pxr::UsdStageRefPtr => pxr::UsdStage,
    pxr::UsdStageWeakPtr => pxr::UsdStage,
];

impl Deref for pxr::UsdStageRefPtr {
    type Target = pxr::UsdStage;

    fn deref(&self) -> &Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "const pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr *"] -> *const pxr::UsdStage as "const pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &*stage_ptr }
    }
}

impl DerefMut for pxr::UsdStageRefPtr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr *"] -> *mut pxr::UsdStage as "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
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
            cpp!([self as "const pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr *"] -> *const pxr::UsdStage as "const pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &*stage_ptr }
    }
}

impl DerefMut for pxr::UsdStageWeakPtr {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let stage_ptr = unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr *"] -> *mut pxr::UsdStage as "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *stage_ptr }
    }
}

impl From<&pxr::UsdStageWeakPtr> for Pin<Box<pxr::UsdStageRefPtr>> {
    fn from(value: &pxr::UsdStageWeakPtr) -> Self {
        let stage_ptr = unsafe {
            cpp!([value as "const pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr *"] -> pxr::UsdStageRefPtr as "pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
                return pxr::UsdStageRefPtr(*value);
            })
        };
        Box::pin(stage_ptr)
    }
}

impl From<&pxr::UsdStageRefPtr> for Pin<Box<pxr::UsdStageWeakPtr>> {
    fn from(value: &pxr::UsdStageRefPtr) -> Self {
        let stage_ptr = unsafe {
            cpp!([value as "const pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr *"] -> pxr::UsdStageWeakPtr as "pxrInternal_v0_22__pxrReserved__::UsdStageWeakPtr" {
                return pxr::UsdStageWeakPtr(*value);
            })
        };
        Box::pin(stage_ptr)
    }
}

/// Conversions between `pxr::UsdStageWeakPtr` and `pxr::UsdStageWeakPtr_AutocxxConcrete` (exactly the same type)
mod autocxx_conversions {
    use crate::pxr;

    impl From<pxr::UsdStageWeakPtr> for pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: pxr::UsdStageWeakPtr) -> Self {
            unsafe { *std::mem::transmute::<_, Box<Self>>(Box::new(value)) }
        }
    }

    impl From<pxr::UsdStageWeakPtr_AutocxxConcrete> for pxr::UsdStageWeakPtr {
        fn from(value: pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { *std::mem::transmute::<_, Box<Self>>(Box::new(value)) }
        }
    }

    impl From<&pxr::UsdStageWeakPtr> for &pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr> for &mut pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &mut pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr> for &pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &mut pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&pxr::UsdStageWeakPtr_AutocxxConcrete> for &pxr::UsdStageWeakPtr {
        fn from(value: &pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr_AutocxxConcrete> for &mut pxr::UsdStageWeakPtr {
        fn from(value: &mut pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr_AutocxxConcrete> for &pxr::UsdStageWeakPtr {
        fn from(value: &mut pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }
}
