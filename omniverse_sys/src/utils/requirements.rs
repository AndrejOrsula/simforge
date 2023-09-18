use crate::{
    carb_app_version_compiletime, carb_app_version_runtime, error::OmniError, result::Result,
};
use semver::VersionReq;

/// Verifies that the current environment meets the requirements of the carb app.
pub fn verify_carb_app_requirements() -> Result<()> {
    let compiletime_version = carb_app_version_compiletime()?;
    let runtime_version = carb_app_version_runtime()?;

    // Check if the compile time and runtime versions are compatible
    let req = VersionReq::parse(&format!(
        ">={}.{}",
        compiletime_version.major, compiletime_version.minor
    ))
    .unwrap();
    if !req.matches(&runtime_version) {
        return Err(OmniError::DependencyError(format!(
            "The compile time version of the carb app is \"{}\" but the runtime version is \"{}\"",
            compiletime_version, runtime_version
        )));
    }

    Ok(())
}
