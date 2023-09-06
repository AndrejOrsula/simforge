use crate::result::Result;
use semver::Version;

/// Returns the version of CARB APP during runtime.
pub fn carb_app_version_runtime() -> Result<Version> {
    Ok(Version::parse(&parse_carb_app_version_as_string_runtime()?)?)
}

/// Returns the version of CARB APP during build time.
pub fn carb_app_version_compiletime() -> Result<Version> {
    Ok(Version::parse(
        &parse_carb_app_version_as_string_compiletime()?,
    )?)
}

fn parse_carb_app_version_as_string_runtime() -> Result<String> {
    let carb_app_info = std::fs::read_to_string(crate::carb_app_path().join("PACKAGE-INFO.yaml"))?;
    Ok(carb_app_info
        .split("\n")
        .find(|line| line.starts_with("Version:"))
        .and_then(|line| {
            Some(
                line.split(":").collect::<Vec<&str>>()[1]
                    .split("+")
                    .collect::<Vec<&str>>()[0]
                    .trim(),
            )
        })
        .ok_or(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Failed to parse version string.",
        ))?
        .to_string())
}

fn parse_carb_app_version_as_string_compiletime() -> Result<String> {
    let carb_app_info = include_str!(concat!(env!("CARB_APP_PATH"), "/PACKAGE-INFO.yaml"));
    Ok(carb_app_info
        .split("\n")
        .find(|line| line.starts_with("Version:"))
        .and_then(|line| {
            Some(
                line.split(":").collect::<Vec<&str>>()[1]
                    .split("+")
                    .collect::<Vec<&str>>()[0]
                    .trim(),
            )
        })
        .ok_or(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Failed to parse version string.",
        ))?
        .to_string())
}
