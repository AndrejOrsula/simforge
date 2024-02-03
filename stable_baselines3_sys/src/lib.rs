//! Rust FFI bindings for Python implementation of `Stable Baselines3`

// include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
include!("ffi.rs");
pub use stable_baselines3::*;

pub mod contrib {
    include!("sb3_contrib.rs");
    pub use sb3_contrib::*;
}

mod manual_bindings;
