use crate::{bpy, result::Result};
use semver::Version;

/// Returns the version of the Python module of Blender (`bpy`).
pub fn bpy_version() -> Result<Version> {
    let bpy_version = bpy::app::version()?;
    Ok(Version::new(
        u64::from(bpy_version[0]),
        u64::from(bpy_version[1]),
        u64::from(bpy_version[2]),
    ))
}

/// Returns the major version of the Python module of Blender (`bpy`).
pub fn bpy_version_major() -> Result<u8> {
    Ok(bpy::app::version()?[0])
}

/// Returns the minor version of the Python module of Blender (`bpy`).
pub fn bpy_version_minor() -> Result<u8> {
    Ok(bpy::app::version()?[1])
}

/// Returns the patch (version) of the Python module of Blender (`bpy`).
pub fn bpy_version_patch() -> Result<u8> {
    Ok(bpy::app::version()?[2])
}
