//! Generator, request, output, and manifest contracts.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    AssetRecipe, CancellationToken, GenerationLimits, GeometrySource, GeometryStats, OutputFormat,
    Result, Seed, seed,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Declared execution arrangement for a generator.
pub enum ExecutionModel {
    /// The generator runs in the caller's process.
    InProcess,
    /// The descriptor identifies an isolated-process execution model.
    ///
    /// This value alone does not create or manage a process.
    IsolatedProcess,
}

/// Stable identity and advertised capabilities of a generator.
///
/// Change `version` when output behavior changes. `formats` lists encodings the
/// generator accepts; it does not certify compatibility with every consumer.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct GeneratorDescriptor {
    /// Stable registry ID, matched against [`AssetRecipe::generator`].
    pub id: String,
    /// Version changed when output behavior changes.
    pub version: String,
    /// Formats accepted by this generator.
    pub formats: Vec<OutputFormat>,
    /// Declared execution arrangement; does not itself create a worker.
    pub execution: ExecutionModel,
}

impl GeneratorDescriptor {
    /// Create a generator identity and its advertised capabilities.
    ///
    /// This constructor does not validate the values. The engine checks the
    /// ID and version during registration and checks identity and formats when
    /// generating.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        formats: Vec<OutputFormat>,
        execution: ExecutionModel,
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            formats,
            execution,
        }
    }
}

/// A generated file's staging-relative path and declared format.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ProducedArtifact {
    /// Relative path inside the request's staging directory.
    pub path: PathBuf,
    /// Format declared for this file.
    pub format: OutputFormat,
}

impl ProducedArtifact {
    /// Create a produced file declaration relative to the staging directory.
    ///
    /// This constructor does not validate the path or format. The engine checks
    /// produced files and requested-format coverage before publication.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, format: OutputFormat) -> Self {
        Self {
            path: path.into(),
            format,
        }
    }
}

/// Generator output written to its staging directory.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationOutput {
    /// Files produced inside the request's staging directory.
    pub artifacts: Vec<ProducedArtifact>,
    /// Backend-reported geometry counts and optional bounds.
    pub metrics: GeometryStats,
    /// String metadata copied into the published manifest.
    pub metadata: BTreeMap<String, String>,
}

impl GenerationOutput {
    /// Create a generation result with empty metadata.
    ///
    /// Assign [`GenerationOutput::metadata`] afterward when needed. This
    /// constructor does not validate the result; the engine checks metrics and
    /// artifacts before publication.
    #[must_use]
    pub fn new(artifacts: Vec<ProducedArtifact>, metrics: GeometryStats) -> Self {
        Self {
            artifacts,
            metrics,
            metadata: BTreeMap::new(),
        }
    }
}

/// Borrowed inputs for one generator call. The engine owns the fresh staging
/// directory through [`Generator::generate`]. Backends should check
/// `cancellation` during long work.
#[derive(Debug)]
#[non_exhaustive]
pub struct GenerationRequest<'request> {
    /// Validated recipe for this variant.
    pub recipe: &'request AssetRecipe,
    /// Fresh engine-owned directory in which to write artifacts.
    pub output_dir: &'request Path,
    /// Requested output formats, sorted by the engine.
    pub formats: &'request [OutputFormat],
    /// Seed for this variant.
    pub seed: Seed,
    /// Limits applied to this generation.
    pub limits: &'request GenerationLimits,
    /// Shared cooperative cancellation signal.
    pub cancellation: &'request CancellationToken,
}

impl<'request> GenerationRequest<'request> {
    /// Borrow the inputs and limits for one generator invocation.
    ///
    /// This constructor only groups borrowed values. The engine validates the
    /// recipe and limits before invoking a generator.
    #[must_use]
    pub fn new(
        recipe: &'request AssetRecipe,
        output_dir: &'request Path,
        formats: &'request [OutputFormat],
        seed: Seed,
        limits: &'request GenerationLimits,
        cancellation: &'request CancellationToken,
    ) -> Self {
        Self {
            recipe,
            output_dir,
            formats,
            seed,
            limits,
            cancellation,
        }
    }
}

/// Caller-thread backend interface. Implementations receive a fresh staging
/// directory and must declare every external input that can affect output.
pub trait Generator {
    /// Return identity and advertised formats. The descriptor ID must match
    /// the recipe's `generator`. The engine removes duplicate formats.
    fn descriptor(&self) -> GeneratorDescriptor;

    /// Generate one variant in the fresh staging directory and return every
    /// artifact as a relative path with its format. The engine validates paths,
    /// format coverage, sizes, metrics, and cancellation before publication.
    /// Errors discard staging.
    ///
    /// # Errors
    ///
    /// Returns a backend-specific error when generation fails.
    fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput>;

    /// List every file that may affect output. The default includes direct
    /// geometry imports. Override it for sidecars, compound formats, or
    /// extension resources and return the full dependency closure. The engine
    /// resolves paths from the process working directory and requires regular
    /// files. Omitted files do not contribute to cache identity.
    ///
    /// # Errors
    ///
    /// Returns a backend error when input discovery fails.
    fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
        Ok(recipe
            .objects
            .iter()
            .filter_map(|object| match &object.geometry {
                GeometrySource::Import { path } => Some(path.clone()),
                GeometrySource::Graph { .. } | GeometrySource::Mesh { .. } => None,
            })
            .collect())
    }

    /// List inputs with cancellation checks. The default checks before and
    /// after [`Generator::input_files`]. Long-running discovery should override
    /// this method and check the token during enumeration.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Cancelled`] when cancellation is requested, or the
    /// error returned by [`Generator::input_files`].
    fn input_files_cancellable(
        &self,
        recipe: &AssetRecipe,
        cancellation: &CancellationToken,
    ) -> Result<Vec<PathBuf>> {
        cancellation.check()?;
        let files = self.input_files(recipe)?;
        cancellation.check()?;
        Ok(files)
    }
}

/// Manifest entry for one generated file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Artifact {
    /// Relative path within the published generation directory.
    pub path: PathBuf,
    /// Declared encoding of the artifact.
    pub format: OutputFormat,
    /// Artifact byte length.
    pub bytes: u64,
    /// Lowercase BLAKE3 digest of the artifact bytes.
    pub blake3: String,
}

impl Artifact {
    /// Create a manifest entry without validating its path, size, or digest.
    #[must_use]
    pub fn new(
        path: impl Into<PathBuf>,
        format: OutputFormat,
        bytes: u64,
        blake3: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            format,
            bytes,
            blake3: blake3.into(),
        }
    }
}

/// Versioned record for one published variant. The engine derives `key` from
/// the recipe, generator, seed, formats, limits, and declared input paths and
/// contents. Cached artifact sizes and BLAKE3 digests are rechecked.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetManifest {
    /// Manifest schema version.
    pub schema_version: u32,
    /// Engine cache and output identity key.
    pub key: String,
    /// Versioned canonical recipe digest.
    pub recipe_hash: String,
    /// Generator identity and advertised capabilities.
    pub generator: GeneratorDescriptor,
    /// Seed used for this variant.
    pub seed: Seed,
    /// Files published for the requested formats.
    pub artifacts: Vec<Artifact>,
    /// Backend-reported geometry metrics.
    pub metrics: GeometryStats,
    /// String metadata returned by the generator.
    pub metadata: BTreeMap<String, String>,
}

impl AssetManifest {
    /// Create a schema-version 1 manifest with empty metadata. This does not
    /// establish engine identity or validate fields.
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        recipe_hash: impl Into<String>,
        generator: GeneratorDescriptor,
        seed: Seed,
        artifacts: Vec<Artifact>,
        metrics: GeometryStats,
    ) -> Self {
        Self {
            schema_version: 1,
            key: key.into(),
            recipe_hash: recipe_hash.into(),
            generator,
            seed,
            artifacts,
            metrics,
            metadata: BTreeMap::new(),
        }
    }
}

/// Hash serialized data with a domain and version prefix. Use stable field
/// ordering when the serialization defines identity.
///
/// # Errors
///
/// Returns [`crate::Error::Json`] if serializing `value` fails.
pub fn canonical_hash(domain: &str, version: u32, value: &impl Serialize) -> Result<String> {
    let bytes = serde_json::to_vec(value)?;
    Ok(seed::versioned_hash(domain.as_bytes(), version, &bytes))
}
