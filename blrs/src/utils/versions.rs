use crate::{error::Result, python::bpy};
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

/// Returns the version of the Python module of Blender (`bpy`).
pub fn bpy_version_major() -> Result<u8> {
    Ok(bpy::app::version()?[0])
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn bpy_version_minor() -> Result<u8> {
    Ok(bpy::app::version()?[1])
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn bpy_version_patch() -> Result<u8> {
    Ok(bpy::app::version()?[2])
}
