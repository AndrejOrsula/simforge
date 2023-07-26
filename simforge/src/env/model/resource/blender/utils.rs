use crate::{bind_python, bind_python_multi, utils::Result};
use pyo3::prelude::*;
use pyo3::{
    intern,
    types::{PyAny, PyDict, PyModule, PyTuple},
    Python,
};
use std::collections::HashSet;

bind_python! {
    /// <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.read_factory_settings>
    bpy.ops.wm.read_factory_settings() => pub read_factory_settings(use_empty: bool) -> Result<HashSet<String>>
}
bind_python! {
    /// <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
    bpy.app.background => pub is_app_background() -> Result<bool>
}
bind_python! {
    /// <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
    bpy.app.version => pub bpy_version() -> Result<[u8; 3]>
}

/// <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.binary_path>
pub fn autoupdate_blender_binary_path() -> Result<()> {
    bind_python_multi! {
        { bpy.app.binary_path => blender_binary_path() -> Result<String> }
        { bpy.app.binary_path = set_blender_binary_path(path: &str) }
        { shutil.which() => shutil_which(cmd: &str) -> Result<Option<String>> }
    }

    let binary_path = blender_binary_path()?;
    if !binary_path.is_empty() {
        return Ok(());
    }

    if let Some(cmd) = shutil_which("blender")? {
        set_blender_binary_path(&cmd)?;
    } else {
        eprintln!("Unable to find blender!");
    }

    Ok(())
}

pub fn bpy_version_string() -> Result<String> {
    Ok(bpy_version()?
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join("."))
}

pub fn bpy_version_major() -> Result<u8> {
    Ok(bpy_version()?[0])
}

pub fn bpy_version_minor() -> Result<u8> {
    Ok(bpy_version()?[1])
}

pub fn bpy_version_patch() -> Result<u8> {
    Ok(bpy_version()?[2])
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn version() -> Result<()> {
        // Act
        let version = bpy_version()?;
        let version_major = bpy_version_major()?;
        let version_minor = bpy_version_minor()?;
        let version_patch = bpy_version_patch()?;
        let version_string = bpy_version_string()?;

        // Assert
        assert_eq!(version_major, version[0]);
        assert_eq!(version_minor, version[1]);
        assert_eq!(version_patch, version[2]);
        assert_eq!(
            version_string
                .split(".")
                .map(|v| v.parse::<u8>().unwrap())
                .collect::<Vec<_>>(),
            version
        );

        Ok(())
    }
}
