// use crate::pxr;
// use cpp::{cpp, cpp_class};
// use std::{
//     ops::{Deref, DerefMut},
//     pin::Pin,
// };

// // impl Deref for StageRefPtr {
// //     type Target = pxr::UsdStage;

// //     fn deref(&self) -> &Self::Target {
// //         let stage_ptr = unsafe {
// //             cpp!([self as "const pxr::UsdStageRefPtr *"] -> *const pxr::UsdStage as "const pxr::TfRefPtr<pxrInternal_v0_23::UsdStage>" {
// //                 return *self;
// //             })
// //         };
// //         unsafe { &*stage_ptr }
// //     }
// // }

// // impl DerefMut for StageRefPtr {
// //     fn deref_mut(&mut self) -> &mut Self::Target {
// //         let stage_ptr = unsafe {
// //             cpp!([self as "pxr::UsdStageRefPtr *"] -> *mut pxr::UsdStage as "pxr::TfRefPtr<pxrInternal_v0_23::UsdStage>" {
// //                 return *self;
// //             })
// //         };
// //         unsafe { &mut *stage_ptr }
// //     }
// // }
