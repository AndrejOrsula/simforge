//! Delivered-artifact integrity verification.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use simforge_core::AssetManifest;
use simforge_core::CancellationToken;
use simforge_core::Error;
use simforge_core::GenerationLimits;
use simforge_core::OutputFormat;
use simforge_core::Result;

use super::engine::{self, MANIFEST_FILE, MANIFEST_SCHEMA_VERSION};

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

    let supplied = path.as_ref();
    // `lstat` follows a symlink named with a trailing separator or `.` (`link/`), so
    // inspect the path rebuilt from its components, which drops both.
    let inspected = supplied.components().collect::<PathBuf>();
    let metadata = fs::symlink_metadata(&inspected).map_err(|error| {
        Error::Cache(format!(
            "cannot inspect delivered asset path {}: {error}",
            supplied.display()
        ))
    })?;
    let (directory, manifest_path) = if metadata.file_type().is_symlink() {
        return Err(Error::Cache(format!(
            "delivered asset path is a symlink: {}",
            supplied.display()
        )));
    } else if metadata.is_dir() {
        (supplied.to_path_buf(), supplied.join(MANIFEST_FILE))
    } else if metadata.is_file() {
        let directory = supplied
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        (directory.to_path_buf(), supplied.to_path_buf())
    } else {
        return Err(Error::Cache(format!(
            "delivered asset path is neither a directory nor a regular manifest: {}",
            supplied.display()
        )));
    };
    let directory_meta = fs::symlink_metadata(&directory).map_err(|error| {
        Error::Cache(format!(
            "cannot inspect delivered directory {}: {error}",
            directory.display()
        ))
    })?;
    if directory_meta.file_type().is_symlink() || !directory_meta.is_dir() {
        return Err(Error::Cache(format!(
            "delivered asset directory is not a regular directory: {}",
            directory.display()
        )));
    }
    let manifest_meta = fs::symlink_metadata(&manifest_path).map_err(|error| {
        Error::Cache(format!(
            "cannot inspect delivered manifest {}: {error}",
            manifest_path.display()
        ))
    })?;
    if manifest_meta.file_type().is_symlink() || !manifest_meta.is_file() {
        return Err(Error::Cache(format!(
            "delivered manifest is not a regular file: {}",
            manifest_path.display()
        )));
    }
    let encoded =
        engine::read_manifest(&manifest_path, cancellation).map_err(|error| match error {
            Error::Cancelled => Error::Cancelled,
            other => Error::Cache(format!("cannot read delivered manifest: {other}")),
        })?;
    let manifest: AssetManifest = serde_json::from_slice(&encoded)
        .map_err(|error| Error::Cache(format!("invalid delivered manifest: {error}")))?;
    validate_delivered_manifest(&manifest, &options.limits)?;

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

fn verify_delivered_artifacts(
    directory: &Path,
    manifest: &AssetManifest,
    options: &VerifyOptions,
    cancellation: &CancellationToken,
) -> Result<u64> {
    let allowed: BTreeSet<_> = options.expected_formats.as_ref().map_or_else(
        || manifest.generator.formats.iter().copied().collect(),
        |formats| formats.iter().copied().collect(),
    );
    if options.expected_formats.as_ref().is_some_and(|formats| {
        formats
            .iter()
            .any(|format| !manifest.generator.formats.contains(format))
    }) {
        return Err(Error::InvalidRecipe(
            "expected format is not advertised by the manifest generator".into(),
        ));
    }
    let mut covered = BTreeSet::new();
    let mut seen_paths = BTreeSet::new();
    let mut total_bytes = 0_u64;
    for artifact in &manifest.artifacts {
        cancellation.check()?;
        if !allowed.contains(&artifact.format) || !seen_paths.insert(artifact.path.as_path()) {
            return Err(Error::Cache(
                "artifact format is undeclared or artifact path is duplicated".into(),
            ));
        }
        let artifact_path = engine::safe_artifact_path(directory, &artifact.path)
            .map_err(|error| Error::Cache(format!("invalid artifact path: {error}")))?;
        let remaining = options
            .limits
            .max_artifact_bytes
            .checked_sub(total_bytes)
            .ok_or_else(|| Error::Cache("artifacts exceed current byte limit".into()))?;
        let digest =
            engine::digest_file(&artifact_path, cancellation, remaining).map_err(|error| {
                match error {
                    Error::Cancelled => Error::Cancelled,
                    other => Error::Cache(format!(
                        "cannot verify artifact {}: {other}",
                        artifact.path.display()
                    )),
                }
            })?;
        if digest.bytes == 0 || digest.bytes != artifact.bytes || digest.blake3 != artifact.blake3 {
            return Err(Error::Cache(format!(
                "artifact {} length or digest mismatch",
                artifact.path.display()
            )));
        }
        total_bytes = total_bytes
            .checked_add(digest.bytes)
            .ok_or_else(|| Error::Cache("artifact byte count overflow".into()))?;
        covered.insert(artifact.format);
    }
    if covered.is_empty()
        || options
            .expected_formats
            .as_ref()
            .is_some_and(|_| covered != allowed)
    {
        return Err(Error::Cache(
            "manifest does not cover every expected format".into(),
        ));
    }
    Ok(total_bytes)
}

fn validate_expected_formats(formats: Option<&[OutputFormat]>) -> Result<()> {
    if let Some(formats) = formats {
        engine::validate_formats(formats)?;
    }
    Ok(())
}

fn validate_delivered_manifest(manifest: &AssetManifest, limits: &GenerationLimits) -> Result<()> {
    let invalid = |message: &str| Error::Cache(format!("invalid delivered manifest: {message}"));
    if manifest.schema_version != MANIFEST_SCHEMA_VERSION {
        return Err(invalid("unsupported schema version"));
    }
    if !is_digest(&manifest.key) || !is_digest(&manifest.recipe_hash) {
        return Err(invalid(
            "key or recipe hash is not a lowercase BLAKE3 digest",
        ));
    }
    if manifest.generator.id.trim().is_empty()
        || manifest.generator.version.trim().is_empty()
        || manifest.generator.formats.is_empty()
    {
        return Err(invalid("generator identity or capabilities are empty"));
    }
    let generator_formats: BTreeSet<_> = manifest.generator.formats.iter().copied().collect();
    if generator_formats.len() != manifest.generator.formats.len() {
        return Err(invalid("generator capabilities contain duplicate formats"));
    }
    if manifest.artifacts.is_empty() {
        return Err(invalid("manifest has no artifacts"));
    }
    for artifact in &manifest.artifacts {
        if !generator_formats.contains(&artifact.format) || !is_digest(&artifact.blake3) {
            return Err(invalid("artifact format or digest is invalid"));
        }
    }
    engine::validate_metrics(manifest.metrics, limits)
        .map_err(|error| Error::Cache(format!("invalid delivered metrics: {error}")))?;
    let metrics = manifest.metrics;
    if (metrics.vertices > 0) != metrics.bounds.is_some()
        || (metrics.vertices > 0 && metrics.objects == 0)
        || (metrics.triangles > 0 && metrics.vertices == 0)
    {
        return Err(invalid("geometry counts and bounds are inconsistent"));
    }
    Ok(())
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
