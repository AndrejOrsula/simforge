use super::{python::bpy, BPY_THREAD_ID};
use crate::error::{Result, SimforgeError};
use pyo3::{types::PyModule, Python};
use semver::{Version, VersionReq};

/// Verifies that the current environment meets the requirements to use the Python API of Blender.
pub fn verify_requirements_blender() -> Result<()> {
    const REQ_SEMVER_PYTHON: &'static str = "3.10";
    const REQ_SEMVER_BPY: &'static str = ">=3.5";

    // Version of Python
    let req_python = VersionReq::parse(REQ_SEMVER_PYTHON).unwrap();
    let python_version: Version = Python::with_gil(|py| {
        let python_version = py.version_info();
        Version::new(
            python_version.major as u64,
            python_version.minor as u64,
            python_version.patch as u64,
        )
    });
    if !req_python.matches(&python_version) {
        return Err(SimforgeError::DependencyError(format!(
            "The Python module of Blender (`bpy`) requires Python \"{}\" but the current version is \"{}\"",
            REQ_SEMVER_PYTHON,
            python_version
        )));
    }

    // Check if `bpy` module can be imported
    Python::with_gil(|py| -> Result<()> {
        PyModule::import(py, "bpy")?;
        Ok(())
    })
    .map_err(|err| {
        SimforgeError::DependencyError(format!(
            "Unable to import the Python module of Blender (`bpy`): {}",
            err
        ))
    })?;

    // Version of `bpy` module
    let req_bpy = VersionReq::parse(REQ_SEMVER_BPY).unwrap();
    let bpy_version = bpy_version()?;
    if !req_bpy.matches(&bpy_version) {
        return Err(SimforgeError::DependencyError(format!(
            "The required version of the Python module of Blender (`bpy`) is \"{}\" but the current version is \"{}\"",
            REQ_SEMVER_BPY,
            bpy_version
        )));
    }

    Ok(())
}

/// Autodetects and sets the path of the Blender binary to make it accessible within `bpy` module
/// via `bpy.app.binary_path`.
///
/// # Errors
///
/// Returns error if `which blender` is unable to find the path of the Blender binary.
pub fn try_autodetect_blender_binary_path() -> Result<()> {
    if let Ok(cmd) = which::which("blender") {
        bpy::app::set_binary_path(cmd.to_str().unwrap())
    } else {
        Err(SimforgeError::DependencyError(
            "Unable to find the path of the Blender binary".to_string(),
        ))
    }
}

// pub fn set_binary_path

/// Returns the thread in which the Python API of Blender is instantiated.
/// Returns `None` if the Python API of Blender has not been instantiated yet.
pub fn bpy_thread_id() -> Option<std::thread::ThreadId> {
    *BPY_THREAD_ID.lock().unwrap()
}

/// Returns true if the current thread is the thread in which the Python API of Blender is instantiated
/// or if the Python API of Blender has not been instantiated yet.
/// Returns false otherwise if called from a different thread.
pub fn is_current_thread_compatible() -> bool {
    bpy_thread_id().map_or(true, |bpy_thread_id| {
        std::thread::current().id() == bpy_thread_id
    })
}

/// Returns the version of the Python module of Blender (`bpy`).
pub fn bpy_version() -> Result<Version> {
    let bpy_version = bpy::app::version()?;
    Ok(Version::new(
        bpy_version[0] as u64,
        bpy_version[1] as u64,
        bpy_version[2] as u64,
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
