use crate::pxr;
use cpp::{cpp, cpp_class};
use std::{
    ops::{Deref, DerefMut},
    pin::Pin,
};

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
        let mut stage_ptr = unsafe {
            cpp!([self as "pxr::UsdStageRefPtr *"] -> *mut pxr::UsdStage as "pxr::UsdStageRefPtr" {
                return *self;
            })
        };
        unsafe { &mut *stage_ptr }
    }
}

// TODO: TfRefPtr is wrong here, it should be TfWeakPtr but it causes C++ errors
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

impl pxr::UsdStageWeakPtr {
    pub fn define_prim(
        &self,
        path: &pxr::SdfPath,
        type_name: &pxr::TfToken,
    ) -> Pin<Box<pxr::UsdPrim>> {
        let prim = unsafe {
            cpp!([self as "const pxr::UsdStageWeakPtr *", path as "const pxr::SdfPath *", type_name as "const pxr::TfToken *"] -> pxr::UsdPrim as "pxr::UsdPrim" {
                return (*self)->DefinePrim(*path, *type_name);
            })
        };
        Box::into_pin(Box::new(prim))
    }
}

// cpp_class!(pub unsafe struct UsdStageRefPtr as "pxrInternal_v0_23::UsdStageRefPtr");

// cpp_class!(pub unsafe struct UsdStageWeakPtr as "pxrInternal_v0_23::UsdStageWeakPtr");

// impl Deref for StageRefPtr {
//     type Target = pxr::UsdStage;

//     fn deref(&self) -> &Self::Target {
//         let stage_ptr = unsafe {
//             cpp!([self as "const pxr::UsdStageRefPtr *"] -> *const pxr::UsdStage as "const pxr::UsdStageRefPtr" {
//                 return *self;
//             })
//         };
//         unsafe { &*stage_ptr }
//     }
// }

// impl DerefMut for StageRefPtr {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         let stage_ptr = unsafe {
//             cpp!([self as "pxr::UsdStageRefPtr *"] -> *mut pxr::UsdStage as "pxr::UsdStageRefPtr" {
//                 return *self;
//             })
//         };
//         unsafe { &mut *stage_ptr }
//     }
// }

// crate::macros::impl_extern_type! {
//     [Trivial]
//     pxr::UsdStageRefPtr = "pxrInternal_v0_23::UsdStageRefPtr"
//     pxr::UsdStageWeakPtr = "pxrInternal_v0_23::UsdStageWeakPtr"
// }

// unsafe impl cxx::private::VectorElement for pxr::UsdStageRefPtr {
//     fn __typename(f: &mut ::cxx::core::fmt::Formatter<'_>) -> ::cxx::core::fmt::Result {
//         f.write_str("UsdStageRefPtr")
//     }
//     fn __vector_new() -> *mut ::cxx::CxxVector<pxr::UsdStageRefPtr> {
//         extern "C" {
//             #[link_name = "cxxbridge1$std$vector$pxrInternal_v0_23$UsdStageRefPtr$new"]
//             fn __vector_new() -> *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>;
//         }
//         unsafe { __vector_new() }
//     }
//     fn __vector_size(v: &::cxx::CxxVector<pxr::UsdStageRefPtr>) -> usize {
//         extern "C" {
//             #[link_name = "cxxbridge1$std$vector$pxrInternal_v0_23$UsdStageRefPtr$size"]
//             fn __vector_size(_: &::cxx::CxxVector<pxr::UsdStageRefPtr>) -> usize;
//         }
//         unsafe { __vector_size(v) }
//     }
//     unsafe fn __get_unchecked(
//         v: *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>,
//         pos: usize,
//     ) -> *mut pxr::UsdStageRefPtr {
//         extern "C" {
//             #[link_name = "cxxbridge1$std$vector$pxrInternal_v0_23$UsdStageRefPtr$get_unchecked"]
//             fn __get_unchecked(
//                 v: *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>,
//                 pos: usize,
//             ) -> *mut ::cxx::core::ffi::c_void;
//         }
//         __get_unchecked(v, pos) as *mut pxr::UsdStageRefPtr
//     }
//     unsafe fn __push_back(
//         this: ::cxx::core::pin::Pin<&mut ::cxx::CxxVector<pxr::UsdStageRefPtr>>,
//         value: &mut ::cxx::core::mem::ManuallyDrop<pxr::UsdStageRefPtr>,
//     ) {
//         extern "C" {
//             #[link_name = "cxxbridge1$std$vector$pxrInternal_v0_23$UsdStageRefPtr$push_back"]
//             fn __push_back(
//                 this: ::cxx::core::pin::Pin<&mut ::cxx::CxxVector<pxr::UsdStageRefPtr>>,
//                 value: *mut ::cxx::core::ffi::c_void,
//             );
//         }
//         __push_back(
//             this,
//             value as *mut ::cxx::core::mem::ManuallyDrop<pxr::UsdStageRefPtr>
//                 as *mut ::cxx::core::ffi::c_void,
//         );
//     }
//     unsafe fn __pop_back(
//         this: ::cxx::core::pin::Pin<&mut ::cxx::CxxVector<pxr::UsdStageRefPtr>>,
//         out: &mut ::cxx::core::mem::MaybeUninit<pxr::UsdStageRefPtr>,
//     ) {
//         extern "C" {
//             #[link_name = "cxxbridge1$std$vector$pxrInternal_v0_23$UsdStageRefPtr$pop_back"]
//             fn __pop_back(
//                 this: ::cxx::core::pin::Pin<&mut ::cxx::CxxVector<pxr::UsdStageRefPtr>>,
//                 out: *mut ::cxx::core::ffi::c_void,
//             );
//         }
//         __pop_back(
//             this,
//             out as *mut ::cxx::core::mem::MaybeUninit<pxr::UsdStageRefPtr>
//                 as *mut ::cxx::core::ffi::c_void,
//         );
//     }
//     fn __unique_ptr_null() -> ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void> {
//         extern "C" {
//             #[link_name = "cxxbridge1$unique_ptr$std$vector$pxrInternal_v0_23$UsdStageRefPtr$null"]
//             fn __unique_ptr_null(
//                 this: *mut ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//             );
//         }
//         let mut repr = ::cxx::core::mem::MaybeUninit::uninit();
//         unsafe { __unique_ptr_null(&mut repr) }
//         repr
//     }
//     unsafe fn __unique_ptr_raw(
//         raw: *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>,
//     ) -> ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void> {
//         extern "C" {
//             #[link_name = "cxxbridge1$unique_ptr$std$vector$pxrInternal_v0_23$UsdStageRefPtr$raw"]
//             fn __unique_ptr_raw(
//                 this: *mut ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//                 raw: *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>,
//             );
//         }
//         let mut repr = ::cxx::core::mem::MaybeUninit::uninit();
//         __unique_ptr_raw(&mut repr, raw);
//         repr
//     }
//     unsafe fn __unique_ptr_get(
//         repr: ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//     ) -> *const ::cxx::CxxVector<pxr::UsdStageRefPtr> {
//         extern "C" {
//             #[link_name = "cxxbridge1$unique_ptr$std$vector$pxrInternal_v0_23$UsdStageRefPtr$get"]
//             fn __unique_ptr_get(
//                 this: *const ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//             ) -> *const ::cxx::CxxVector<pxr::UsdStageRefPtr>;
//         }
//         __unique_ptr_get(&repr)
//     }
//     unsafe fn __unique_ptr_release(
//         mut repr: ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//     ) -> *mut ::cxx::CxxVector<pxr::UsdStageRefPtr> {
//         extern "C" {
//             #[link_name = "cxxbridge1$unique_ptr$std$vector$pxrInternal_v0_23$UsdStageRefPtr$release"]
//             fn __unique_ptr_release(
//                 this: *mut ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//             ) -> *mut ::cxx::CxxVector<pxr::UsdStageRefPtr>;
//         }
//         __unique_ptr_release(&mut repr)
//     }
//     unsafe fn __unique_ptr_drop(
//         mut repr: ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//     ) {
//         extern "C" {
//             #[link_name = "cxxbridge1$unique_ptr$std$vector$pxrInternal_v0_23$UsdStageRefPtr$drop"]
//             fn __unique_ptr_drop(
//                 this: *mut ::cxx::core::mem::MaybeUninit<*mut ::cxx::core::ffi::c_void>,
//             );
//         }
//         __unique_ptr_drop(&mut repr);
//     }
// }
