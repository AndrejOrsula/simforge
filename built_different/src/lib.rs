//! The `build_different` crate that can reduce the boilerplace in build scripts for some of your crates.
//! It is especially useful for `*sys` crates that need to download C/C++ source code or binaries.

pub mod download;
pub mod patch;
pub mod utils;

pub use download::download_and_uncompress;
pub use patch::{apply_patch, apply_patches, apply_patches_in_duplicate_dir};
pub use utils::{
    cache::cache_dir,
    parse::parse_bool_env,
    symlink::{create_symlink, is_symlink_valid},
};
