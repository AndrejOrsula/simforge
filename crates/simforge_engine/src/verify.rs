//! Delivered-artifact integrity verification.

use std::collections::BTreeSet;
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use simforge_core::{
    AssetManifest, CancellationToken, Error, GenerationLimits, OutputFormat, Result,
};

use super::engine::{self, ByteBudget, MANIFEST_FILE, MANIFEST_SCHEMA_VERSION};

/// Bounds and optional exact format coverage for delivered-artifact verification.
///
/// Use [`Default`] and functional record update to set only the options that differ
/// from their defaults.
#[derive(Clone, Debug, Default)]
pub struct VerifyOptions {
    /// Geometry and aggregate artifact bounds applied to the manifest.
    pub limits: GenerationLimits,
    /// When present, require these formats exactly and reject duplicate requests.
    pub expected_formats: Option<Vec<OutputFormat>>,
}

/// Integrity report for a delivered asset directory or its manifest file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct VerificationReport {
    /// Version of this verification report schema.
    pub schema_version: u32,
    /// Canonical directory containing the verified manifest and artifacts.
    pub directory: PathBuf,
    /// Manifest whose declared artifacts passed integrity checks.
    pub manifest: AssetManifest,
    /// Total bytes across the verified artifacts.
    pub total_bytes: u64,
}

/// Verify a delivered directory or `manifest.json` without modifying it.
///
/// Verification checks integrity against manifest claims, not producer identity,
/// geometry semantics, or a filesystem snapshot. Keep files stable throughout
/// the call: a concurrent change restored before the final read may go undetected.
///
/// # Errors
///
/// Returns [`Error::InvalidRecipe`] for invalid format options and [`Error::Cache`]
/// when the manifest or any declared artifact fails verification.
pub fn verify_artifacts(
    path: impl AsRef<Path>,
    options: &VerifyOptions,
) -> Result<VerificationReport> {
    verify_artifacts_cancellable(path, options, &CancellationToken::new())
}

/// Cancellable form of [`verify_artifacts`]. Artifact contents are hashed with
/// bounded streaming reads; cancellation is checked during manifest and artifact reads.
///
/// # Errors
///
/// Returns [`Error::InvalidRecipe`] for invalid format options, [`Error::Cache`]
/// when delivered data fails verification, and [`Error::Cancelled`] when cancelled.
pub fn verify_artifacts_cancellable(
    path: impl AsRef<Path>,
    options: &VerifyOptions,
    cancellation: &CancellationToken,
) -> Result<VerificationReport> {
    validate_expected_formats(options.expected_formats.as_deref())?;
    cancellation.check()?;
    let (directory, manifest_path) = locate_delivery(path.as_ref())?;
    let manifest = load_delivered_manifest(&manifest_path, &options.limits, cancellation)?;
    let total_bytes = verify_delivered_artifacts(&directory, &manifest, options, cancellation)?;
    cancellation.check()?;
    let directory = fs::canonicalize(directory)
        .map_err(|error| Error::Cache(format!("cannot resolve delivered directory: {error}")))?;
    Ok(VerificationReport {
        schema_version: 1,
        directory,
        manifest,
        total_bytes,
    })
}

/// Metadata of `path` itself, never of a symlink's target. Errors name `shown`.
fn inspect(path: &Path, shown: &Path, what: &str) -> Result<Metadata> {
    fs::symlink_metadata(path).map_err(|error| {
        Error::Cache(format!(
            "cannot inspect {what} {}: {error}",
            shown.display()
        ))
    })
}

/// Split a supplied directory or manifest file into the delivered directory and its
/// manifest path.
fn split_delivery(supplied: &Path) -> Result<(PathBuf, PathBuf)> {
    // `lstat` follows a symlink named with a trailing separator or `.` (`link/`), so
    // inspect the path rebuilt from its components, which drops both.
    let inspected = supplied.components().collect::<PathBuf>();
    let metadata = inspect(&inspected, supplied, "delivered asset path")?;
    if metadata.file_type().is_symlink() {
        Err(Error::Cache(format!(
            "delivered asset path is a symlink: {}",
            supplied.display()
        )))
    } else if metadata.is_dir() {
        Ok((supplied.to_path_buf(), supplied.join(MANIFEST_FILE)))
    } else if metadata.is_file() {
        let directory = supplied
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        Ok((directory.to_path_buf(), supplied.to_path_buf()))
    } else {
        Err(Error::Cache(format!(
            "delivered asset path is neither a directory nor a regular manifest: {}",
            supplied.display()
        )))
    }
}

/// The delivered directory and its manifest path, each checked to be the real thing
/// rather than a symlink to it.
fn locate_delivery(supplied: &Path) -> Result<(PathBuf, PathBuf)> {
    let (directory, manifest_path) = split_delivery(supplied)?;
    if !engine::is_real_dir(&inspect(&directory, &directory, "delivered directory")?) {
        return Err(Error::Cache(format!(
            "delivered asset directory is not a regular directory: {}",
            directory.display()
        )));
    }
    if !engine::is_real_file(&inspect(
        &manifest_path,
        &manifest_path,
        "delivered manifest",
    )?) {
        return Err(Error::Cache(format!(
            "delivered manifest is not a regular file: {}",
            manifest_path.display()
        )));
    }
    Ok((directory, manifest_path))
}

/// Read, parse and validate a delivered manifest.
fn load_delivered_manifest(
    manifest_path: &Path,
    limits: &GenerationLimits,
    cancellation: &CancellationToken,
) -> Result<AssetManifest> {
    let encoded = engine::read_manifest(manifest_path, cancellation).map_err(|error| {
        engine::keep_cancelled(error, |other| {
            Error::Cache(format!("cannot read delivered manifest: {other}"))
        })
    })?;
    let manifest: AssetManifest = serde_json::from_slice(&encoded)
        .map_err(|error| Error::Cache(format!("invalid delivered manifest: {error}")))?;
    validate_delivered_manifest(&manifest, limits)?;
    Ok(manifest)
}

/// Verify every declared artifact and the format coverage; returns the total bytes.
fn verify_delivered_artifacts(
    directory: &Path,
    manifest: &AssetManifest,
    options: &VerifyOptions,
    cancellation: &CancellationToken,
) -> Result<u64> {
    let expected = options.expected_formats.as_deref();
    let allowed = allowed_formats(&manifest.generator.formats, expected)?;
    let mut budget = ByteBudget::new(options.limits.max_artifact_bytes);
    let covered =
        digest_delivered_artifacts(directory, manifest, &allowed, &mut budget, cancellation)?;
    if covered.is_empty() || (expected.is_some() && covered != allowed) {
        return Err(Error::Cache(
            "manifest does not cover every expected format".into(),
        ));
    }
    Ok(budget.used())
}

/// The formats an artifact may have: the expected ones, which the generator must
/// advertise, or every advertised format when none is expected.
fn allowed_formats(
    advertised: &[OutputFormat],
    expected: Option<&[OutputFormat]>,
) -> Result<BTreeSet<OutputFormat>> {
    let Some(expected) = expected else {
        return Ok(advertised.iter().copied().collect());
    };
    if expected.iter().any(|format| !advertised.contains(format)) {
        return Err(Error::InvalidRecipe(
            "expected format is not advertised by the manifest generator".into(),
        ));
    }
    Ok(expected.iter().copied().collect())
}

/// Recheck every declared artifact's path, length and digest within the byte budget,
/// and return the formats they cover.
fn digest_delivered_artifacts(
    directory: &Path,
    manifest: &AssetManifest,
    allowed: &BTreeSet<OutputFormat>,
    budget: &mut ByteBudget,
    cancellation: &CancellationToken,
) -> Result<BTreeSet<OutputFormat>> {
    let mut covered = BTreeSet::new();
    let mut seen_paths = BTreeSet::new();
    for artifact in &manifest.artifacts {
        cancellation.check()?;
        if !allowed.contains(&artifact.format) || !seen_paths.insert(artifact.path.as_path()) {
            return Err(Error::Cache(
                "artifact format is undeclared or artifact path is duplicated".into(),
            ));
        }
        let artifact_path = engine::safe_artifact_path(directory, &artifact.path)
            .map_err(|error| Error::Cache(format!("invalid artifact path: {error}")))?;
        let digest = budget
            .digest(&artifact_path, cancellation)
            .map_err(|error| {
                engine::keep_cancelled(error, |other| {
                    Error::Cache(format!(
                        "cannot verify artifact {}: {other}",
                        artifact.path.display()
                    ))
                })
            })?;
        if !digest.matches(artifact) {
            return Err(Error::Cache(format!(
                "artifact {} length or digest mismatch",
                artifact.path.display()
            )));
        }
        covered.insert(artifact.format);
    }
    Ok(covered)
}

fn validate_expected_formats(formats: Option<&[OutputFormat]>) -> Result<()> {
    if let Some(formats) = formats {
        engine::validate_formats(formats)?;
    }
    Ok(())
}

/// Check a delivered manifest's own claims, reporting the first rule it breaks.
fn validate_delivered_manifest(manifest: &AssetManifest, limits: &GenerationLimits) -> Result<()> {
    let generator = &manifest.generator;
    let advertised: BTreeSet<_> = generator.formats.iter().copied().collect();
    let rules = [
        (
            manifest.schema_version == MANIFEST_SCHEMA_VERSION,
            "unsupported schema version",
        ),
        (
            is_digest(&manifest.key) && is_digest(&manifest.recipe_hash),
            "key or recipe hash is not a lowercase BLAKE3 digest",
        ),
        (
            !(generator.id.trim().is_empty()
                || generator.version.trim().is_empty()
                || generator.formats.is_empty()),
            "generator identity or capabilities are empty",
        ),
        (
            advertised.len() == generator.formats.len(),
            "generator capabilities contain duplicate formats",
        ),
        (!manifest.artifacts.is_empty(), "manifest has no artifacts"),
        (
            manifest.artifacts.iter().all(|artifact| {
                advertised.contains(&artifact.format) && is_digest(&artifact.blake3)
            }),
            "artifact format or digest is invalid",
        ),
    ];
    if let Some((_, message)) = rules.iter().find(|(holds, _)| !holds) {
        return Err(Error::Cache(format!(
            "invalid delivered manifest: {message}"
        )));
    }
    engine::validate_metrics(manifest.metrics, limits)
        .map_err(|error| Error::Cache(format!("invalid delivered metrics: {error}")))?;
    Ok(())
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
