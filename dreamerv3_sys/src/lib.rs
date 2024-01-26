//! Rust FFI bindings for Python implementation of `DreamerV3`;

// include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
include!("ffi.rs");
pub use dreamerv3::*;

mod manual_bindings;
