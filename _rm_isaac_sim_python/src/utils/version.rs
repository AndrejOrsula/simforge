use crate::result::Result;
use semver::Version;

/// Returns the version of the Python module of Blender (`bpy`).
pub fn isaac_sim_version() -> Result<Version> {
    // let isaac_sim_version = bpy::app::version()?;
    // Ok(Version::new(
    //     u64::from(isaac_sim_version[0]),
    //     u64::from(isaac_sim_version[1]),
    //     u64::from(isaac_sim_version[2]),
    // ))
    todo!()
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn isaac_sim_version_major() -> Result<u8> {
    // Ok(bpy::app::version()?[0])
    todo!()
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn isaac_sim_version_minor() -> Result<u8> {
    // Ok(bpy::app::version()?[1])
    todo!()
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn isaac_sim_version_patch() -> Result<u8> {
    // Ok(bpy::app::version()?[2])
    todo!()
}
