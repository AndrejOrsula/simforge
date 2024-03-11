//! Rust FFI bindings for Python implementation of `Stable Baselines3`

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
pub use sb3_contrib as contrib;
pub use stable_baselines3::*;

mod manual_bindings;
