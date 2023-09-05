// //! Raw FFI bindings (`bindgen` and `autocxx`).
// #![allow(non_upper_case_globals)]
// #![allow(non_camel_case_types)]
// #![allow(non_snake_case)]

// use autocxx::prelude::*;
// pub use ffi_cxx::*;

// #[allow(dead_code)]
// pub(crate) mod ffi_bindgen {
//     include!(concat!(env!("OUT_DIR"), "/bindgen.rs"));
// }

// include_cpp! {
//     #include "openusd_sys/pxr.h"

//     // Generate unsafe bindings in `ffi_cxx` module
//     name!(ffi_cxx)
//     safety!(unsafe)

//     // Generate cxx bindings
//     generate!("pxr::")
// }
