//! Generator registration, deterministic batches, and validated artifact caching.
//!
//! Register generators explicitly, then call [`Engine::generate`] or
//! [`Engine::generate_cancellable`]. A successful call returns one
//! [`GenerationRecord`] per requested variant. Each variant is staged and
//! published independently; an error on a later variant can leave earlier
//! records published.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use simforge_core::{
    Artifact, AssetManifest, AssetRecipe, CancellationToken, Error, GenerationLimits,
    GenerationRequest, Generator, GeneratorDescriptor, OutputFormat, ProducedArtifact, Result,
    Seed, canonical_hash,
};

const MANIFEST_FILE: &str = "manifest.json";
const MANIFEST_SCHEMA_VERSION: u32 = 1;
/// Maximum encoded manifest size accepted by cache and delivered-artifact verification.
pub const MAX_MANIFEST_BYTES: usize = 8 * 1024 * 1024;

/// Bounds and optional exact format coverage for delivered-artifact verification.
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
pub struct VerificationReport {
    pub schema_version: u32,
    pub directory: PathBuf,
    pub manifest: AssetManifest,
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
    let metadata = fs::symlink_metadata(supplied).map_err(|error| {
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
    let encoded = read_manifest(&manifest_path, cancellation).map_err(|error| match error {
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
        let artifact_path = safe_artifact_path(directory, &artifact.path)
            .map_err(|error| Error::Cache(format!("invalid artifact path: {error}")))?;
        let remaining = options
            .limits
            .max_artifact_bytes
            .checked_sub(total_bytes)
            .ok_or_else(|| Error::Cache("artifacts exceed current byte limit".into()))?;
        let (bytes, digest) =
            digest_file(&artifact_path, cancellation, remaining).map_err(|error| match error {
                Error::Cancelled => Error::Cancelled,
                other => Error::Cache(format!(
                    "cannot verify artifact {}: {other}",
                    artifact.path.display()
                )),
            })?;
        if bytes == 0 || bytes != artifact.bytes || digest != artifact.blake3 {
            return Err(Error::Cache(format!(
                "artifact {} length or digest mismatch",
                artifact.path.display()
            )));
        }
        total_bytes = total_bytes
            .checked_add(bytes)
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
        validate_formats(formats)?;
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
    validate_metrics(manifest.metrics, limits)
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

/// Inputs controlling one batch.
///
/// `formats` must be nonempty and contain no duplicates. The seed is incremented
/// by one per variant, and the complete range must fit in `u64`. A zero `count`
/// returns an empty vector after recipe, format, and generator capability
/// validation. `limits` apply to recipe validation, declared inputs, generated
/// metrics, artifact bytes, and variant count.
///
/// With `use_cache`, a corrupt entry for the expected key returns [`Error::Cache`]
/// and remains untouched. Without cache reads, each successful run is published
/// in a unique directory. Batch variants publish independently, so a later
/// failure can leave directories published by earlier variants.
#[derive(Clone, Debug)]
pub struct GenerateOptions {
    /// Output root. Published paths are returned in [`GenerationRecord::directory`].
    pub output_dir: PathBuf,
    /// Distinct formats the selected generator must advertise.
    pub formats: Vec<OutputFormat>,
    /// Seed assigned to the first variant.
    pub seed: Seed,
    /// Number of variants to generate.
    pub count: u32,
    /// Read and populate entries keyed by generation identity when true.
    pub use_cache: bool,
    /// Input and output bounds used for this batch.
    pub limits: GenerationLimits,
}

/// One completed variant and its verified manifest.
///
/// `cache_hit` is true when this record reuses an existing validated entry,
/// including when another concurrent generation published the winning entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationRecord {
    pub directory: PathBuf,
    pub manifest: AssetManifest,
    pub cache_hit: bool,
}

/// Explicit generator registry and batch generation engine.
///
/// Registered generator objects are stored and invoked on the thread that calls
/// [`generate`](Self::generate); `ExecutionModel` in a descriptor does not cause
/// this engine to spawn a process. The engine checks recipe and generator
/// capabilities, hashes declared inputs, stages each variant, validates its
/// output, then publishes it. Errors are returned as [`Error`].
pub struct Engine {
    generators: BTreeMap<String, Box<dyn Generator>>,
}

impl fmt::Debug for Engine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let registered_generator_ids: Vec<_> = self.generators.keys().collect();
        formatter
            .debug_struct("Engine")
            .field("registered_generator_ids", &registered_generator_ids)
            .finish()
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Create an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            generators: BTreeMap::new(),
        }
    }

    /// Register a generator under its descriptor ID.
    ///
    /// Registration rejects empty IDs or versions and duplicate IDs. The
    /// descriptor's format list is sorted and deduplicated for later capability
    /// checks. A registered generator remains owned and called by this engine on
    /// the caller's thread; registration does not start a worker.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] for an empty or duplicate generator ID.
    pub fn register(&mut self, generator: Box<dyn Generator>) -> Result<()> {
        let mut descriptor = generator.descriptor();
        descriptor.formats.sort_unstable();
        descriptor.formats.dedup();
        if descriptor.id.trim().is_empty() || descriptor.version.trim().is_empty() {
            return Err(Error::InvalidRecipe(
                "generator ID and version must be nonempty".into(),
            ));
        }
        if self.generators.contains_key(&descriptor.id) {
            return Err(Error::InvalidRecipe(format!(
                "generator {:?} is already registered",
                descriptor.id
            )));
        }
        self.generators.insert(descriptor.id, generator);
        Ok(())
    }

    /// Generate all requested variants without a caller-provided cancellation signal.
    ///
    /// This is equivalent to [`generate_cancellable`](Self::generate_cancellable)
    /// with a new token. Returns [`Error::InvalidRecipe`] for invalid recipe,
    /// formats, limits, or seed range; [`Error::Unsupported`] for an unregistered
    /// generator or unsupported format; and propagates I/O, backend, cache, and
    /// cancellation errors encountered during generation.
    ///
    /// # Errors
    ///
    /// Returns validation, unsupported-generator/format, I/O, backend, cache,
    /// or cancellation errors encountered while generating the variants.
    pub fn generate(
        &self,
        recipe: &AssetRecipe,
        options: &GenerateOptions,
    ) -> Result<Vec<GenerationRecord>> {
        self.generate_cancellable(recipe, options, &CancellationToken::new())
    }

    /// Generate a batch with cooperative cancellation.
    ///
    /// The default input-discovery method checks the token before and after
    /// discovery; implementations doing lengthy discovery should check it while
    /// enumerating. The engine checks the token during input hashing, between
    /// variants and generation stages, and during cache and artifact validation.
    /// Backend generation code must also check the token during long-running work. A
    /// published variant remains published if cancellation or another error
    /// occurs while processing a later variant.
    ///
    /// Cache identity includes the canonical recipe, normalized generator
    /// descriptor, variant seed, sorted requested formats, limits, and the paths,
    /// canonical paths, byte lengths, and BLAKE3 digests of files returned by
    /// [`Generator::input_files_cancellable`]. The engine hashes inputs before
    /// generation and rechecks them before accepting a cache hit or publishing
    /// generated output. Keep those files stable throughout the call: this is
    /// not a filesystem snapshot, and a change restored before a recheck may go
    /// undetected. Missing declared files or incomplete dependency lists cause
    /// errors or incorrect cache reuse, respectively.
    ///
    /// A newly generated variant is written to a temporary directory and
    /// published by a directory rename after validation. This provides per-
    /// variant publication; it does not make the whole batch atomic.
    ///
    /// A corrupt cache entry for the expected key returns [`Error::Cache`] and
    /// is left in place. The engine does not replace it with newly generated data.
    ///
    /// # Errors
    ///
    /// Returns validation, unsupported-generator/format, I/O, backend, cache,
    /// or cancellation errors encountered while generating the variants.
    #[allow(clippy::too_many_lines)] // Keep cancellation and per-variant publication order explicit.
    pub fn generate_cancellable(
        &self,
        recipe: &AssetRecipe,
        options: &GenerateOptions,
        cancellation: &CancellationToken,
    ) -> Result<Vec<GenerationRecord>> {
        recipe.validate(&options.limits)?;
        validate_formats(&options.formats)?;
        let generator = self.generators.get(&recipe.generator).ok_or_else(|| {
            Error::Unsupported(format!(
                "generator {:?} is not registered",
                recipe.generator
            ))
        })?;
        let mut descriptor = generator.descriptor();
        descriptor.formats.sort_unstable();
        descriptor.formats.dedup();
        if descriptor.id != recipe.generator {
            return Err(Error::Backend(format!(
                "registered generator identity changed from {:?} to {:?}",
                recipe.generator, descriptor.id
            )));
        }
        if let Some(format) = options
            .formats
            .iter()
            .find(|f| !descriptor.formats.contains(f))
        {
            return Err(Error::Unsupported(format!(
                "generator {:?} does not support {format:?}",
                descriptor.id
            )));
        }
        if options.count == 0 {
            return Ok(Vec::new());
        }
        if options.count > options.limits.max_variants {
            return Err(Error::InvalidRecipe(format!(
                "requested variant count {} exceeds limit {}",
                options.count, options.limits.max_variants
            )));
        }
        let last_offset = u64::from(options.count - 1);
        options.seed.checked_add(last_offset)?;

        fs::create_dir_all(&options.output_dir)?;
        let output_root = fs::canonicalize(&options.output_dir)?;
        let imports = collect_imports(
            generator.as_ref(),
            recipe,
            options.limits.max_input_bytes,
            cancellation,
        )?;
        let recipe_hash = recipe.canonical_hash()?;
        let mut formats = options.formats.clone();
        formats.sort_unstable();
        let mut records = Vec::new();
        records.try_reserve(options.count as usize).map_err(|_| {
            Error::InvalidRecipe("generation count exceeds available memory".into())
        })?;

        for offset in 0..options.count {
            cancellation.check()?;
            let seed = options.seed.checked_add(u64::from(offset))?;
            let identity = CacheIdentity {
                recipe,
                generator: &descriptor,
                seed,
                formats: &formats,
                limits: &options.limits,
                imports: &imports,
            };
            let key = canonical_hash("simforge.engine.cache", 1, &identity)?;
            let target = output_root.join(&key);
            if options.use_cache && target.exists() {
                let expectation = CacheExpectation {
                    key: &key,
                    recipe_hash: &recipe_hash,
                    generator: &descriptor,
                    seed,
                    formats: &formats,
                    limits: &options.limits,
                    cancellation,
                };
                let manifest = verify_cache(&target, &expectation)?;
                ensure_inputs_unchanged(
                    generator.as_ref(),
                    recipe,
                    &imports,
                    options.limits.max_input_bytes,
                    cancellation,
                )?;
                records.push(GenerationRecord {
                    directory: target,
                    manifest,
                    cache_hit: true,
                });
                continue;
            }

            let staging = tempfile::Builder::new()
                .prefix(".simforge-stage-")
                .tempdir_in(&output_root)?;
            let generated = generator.generate(&GenerationRequest {
                recipe,
                output_dir: staging.path(),
                formats: &formats,
                seed,
                limits: &options.limits,
                cancellation,
            })?;
            cancellation.check()?;
            ensure_inputs_unchanged(
                generator.as_ref(),
                recipe,
                &imports,
                options.limits.max_input_bytes,
                cancellation,
            )?;
            validate_metrics(generated.metrics, &options.limits)?;
            let artifacts = collect_artifacts(
                staging.path(),
                &generated.artifacts,
                &formats,
                options.limits.max_artifact_bytes,
                cancellation,
            )?;
            let manifest = AssetManifest {
                schema_version: MANIFEST_SCHEMA_VERSION,
                key: key.clone(),
                recipe_hash: recipe_hash.clone(),
                generator: descriptor.clone(),
                seed,
                artifacts,
                metrics: generated.metrics,
                metadata: generated.metadata,
            };
            write_manifest(staging.path(), &manifest, cancellation)?;
            cancellation.check()?;
            ensure_inputs_unchanged(
                generator.as_ref(),
                recipe,
                &imports,
                options.limits.max_input_bytes,
                cancellation,
            )?;

            if options.use_cache {
                match fs::rename(staging.path(), &target) {
                    Ok(()) => {
                        // Prevent TempDir cleanup from touching the renamed directory.
                        let _ = staging.keep();
                        sync_directory(&output_root)?;
                        records.push(GenerationRecord {
                            directory: target,
                            manifest,
                            cache_hit: false,
                        });
                    }
                    Err(_error) if target.exists() => {
                        drop(staging);
                        let expectation = CacheExpectation {
                            key: &key,
                            recipe_hash: &recipe_hash,
                            generator: &descriptor,
                            seed,
                            formats: &formats,
                            limits: &options.limits,
                            cancellation,
                        };
                        let winner = verify_cache(&target, &expectation)?;
                        ensure_inputs_unchanged(
                            generator.as_ref(),
                            recipe,
                            &imports,
                            options.limits.max_input_bytes,
                            cancellation,
                        )?;
                        records.push(GenerationRecord {
                            directory: target,
                            manifest: winner,
                            cache_hit: true,
                        });
                    }
                    Err(error) => return Err(Error::Io(error)),
                }
            } else {
                let published = publish_unique(staging, &output_root, &key)?;
                sync_directory(&output_root)?;
                records.push(GenerationRecord {
                    directory: published,
                    manifest,
                    cache_hit: false,
                });
            }
        }
        Ok(records)
    }
}

#[derive(Serialize)]
struct CacheIdentity<'a> {
    recipe: &'a AssetRecipe,
    generator: &'a GeneratorDescriptor,
    seed: Seed,
    formats: &'a [OutputFormat],
    limits: &'a GenerationLimits,
    imports: &'a [ImportIdentity],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct ImportIdentity {
    path: PathBuf,
    canonical_path: PathBuf,
    bytes: u64,
    blake3: String,
}

fn collect_imports(
    generator: &dyn Generator,
    recipe: &AssetRecipe,
    max_bytes: u64,
    cancellation: &CancellationToken,
) -> Result<Vec<ImportIdentity>> {
    let mut imports = Vec::new();
    let mut paths = generator.input_files_cancellable(recipe, cancellation)?;
    cancellation.check()?;
    paths.sort();
    paths.dedup();
    let mut total = 0_u64;
    for path in paths {
        cancellation.check()?;
        let canonical_path = fs::canonicalize(&path)?;
        let remaining = max_bytes.checked_sub(total).ok_or_else(|| {
            Error::InvalidRecipe(format!(
                "declared input files exceed byte limit {max_bytes}"
            ))
        })?;
        let (bytes, digest) = digest_file(&canonical_path, cancellation, remaining)?;
        total = total
            .checked_add(bytes)
            .ok_or_else(|| Error::InvalidRecipe("declared input byte count overflow".into()))?;
        if total > max_bytes {
            return Err(Error::InvalidRecipe(format!(
                "declared input files exceed byte limit {max_bytes}"
            )));
        }
        imports.push(ImportIdentity {
            path,
            canonical_path,
            bytes,
            blake3: digest,
        });
    }
    Ok(imports)
}

fn ensure_inputs_unchanged(
    generator: &dyn Generator,
    recipe: &AssetRecipe,
    expected: &[ImportIdentity],
    max_bytes: u64,
    cancellation: &CancellationToken,
) -> Result<()> {
    let current = collect_imports(generator, recipe, max_bytes, cancellation)?;
    if current != expected {
        return Err(Error::InvalidRecipe(
            "declared input paths or resource contents changed during generation".into(),
        ));
    }
    Ok(())
}

fn digest_file(
    path: &Path,
    cancellation: &CancellationToken,
    max_bytes: u64,
) -> Result<(u64, String)> {
    cancellation.check()?;
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(Error::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("expected a regular file at {}", path.display()),
        )));
    }
    if metadata.len() > max_bytes {
        return Err(Error::InvalidRecipe(format!(
            "file {} exceeds byte limit {max_bytes}",
            path.display()
        )));
    }
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        cancellation.check()?;
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        bytes = bytes
            .checked_add(read as u64)
            .ok_or_else(|| Error::InvalidRecipe("import resource size overflow".into()))?;
        if bytes > max_bytes {
            return Err(Error::InvalidRecipe(format!(
                "file {} exceeds byte limit {max_bytes}",
                path.display()
            )));
        }
        hasher.update(&buffer[..read]);
    }
    Ok((bytes, hasher.finalize().to_hex().to_string()))
}

fn validate_formats(formats: &[OutputFormat]) -> Result<()> {
    if formats.is_empty() {
        return Err(Error::InvalidRecipe(
            "at least one output format is required".into(),
        ));
    }
    let distinct: BTreeSet<_> = formats.iter().copied().collect();
    if distinct.len() != formats.len() {
        return Err(Error::InvalidRecipe(
            "output formats must not contain duplicates".into(),
        ));
    }
    Ok(())
}

fn validate_metrics(
    metrics: simforge_core::GeometryStats,
    limits: &GenerationLimits,
) -> Result<()> {
    if metrics.objects > limits.max_objects
        || metrics.vertices > limits.max_vertices
        || metrics.triangles > limits.max_triangles
    {
        return Err(Error::Backend(
            "generator metrics exceed generation limits".into(),
        ));
    }
    if let Some(bounds) = metrics.bounds
        && (bounds
            .min
            .iter()
            .chain(&bounds.max)
            .any(|value| !value.is_finite())
            || (0..3).any(|axis| bounds.min[axis] > bounds.max[axis]))
    {
        return Err(Error::Backend(
            "generator returned invalid geometry bounds".into(),
        ));
    }
    Ok(())
}

fn collect_artifacts(
    root: &Path,
    produced: &[ProducedArtifact],
    formats: &[OutputFormat],
    max_bytes: u64,
    cancellation: &CancellationToken,
) -> Result<Vec<Artifact>> {
    let expected: BTreeSet<_> = formats.iter().copied().collect();
    let mut covered = BTreeSet::new();
    let mut artifacts = Vec::with_capacity(produced.len());
    let mut total_bytes = 0_u64;
    let mut seen_paths = BTreeSet::new();
    for item in produced {
        cancellation.check()?;
        if !expected.contains(&item.format) {
            return Err(Error::Backend(format!(
                "generator produced unrequested format {:?}",
                item.format
            )));
        }
        let path = safe_artifact_path(root, &item.path)?;
        if !seen_paths.insert(item.path.as_path()) {
            return Err(Error::Backend(format!(
                "generator reported artifact path more than once: {}",
                item.path.display()
            )));
        }
        let remaining = max_bytes
            .checked_sub(total_bytes)
            .ok_or_else(|| Error::Backend(format!("artifacts exceed byte limit {max_bytes}")))?;
        let (bytes, digest) = digest_file(&path, cancellation, remaining)?;
        if bytes == 0 {
            return Err(Error::Backend(format!(
                "generator produced empty artifact {}",
                item.path.display()
            )));
        }
        total_bytes = total_bytes
            .checked_add(bytes)
            .ok_or_else(|| Error::Backend("artifact byte count overflow".into()))?;
        if total_bytes > max_bytes {
            return Err(Error::Backend(format!(
                "artifacts exceed byte limit {max_bytes}"
            )));
        }
        covered.insert(item.format);
        artifacts.push(Artifact {
            path: item.path.clone(),
            format: item.format,
            bytes,
            blake3: digest,
        });
    }
    if covered != expected {
        return Err(Error::Backend(format!(
            "generator output formats {covered:?} do not cover requested formats {expected:?}"
        )));
    }
    artifacts.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(artifacts)
}

fn safe_artifact_path(root: &Path, relative: &Path) -> Result<PathBuf> {
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(Error::Backend(format!(
            "artifact path is not a confined relative path: {}",
            relative.display()
        )));
    }
    let mut current = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            unreachable!()
        };
        current.push(name);
        let metadata = fs::symlink_metadata(&current)?;
        if metadata.file_type().is_symlink() {
            return Err(Error::Backend(format!(
                "artifact path contains a symlink: {}",
                relative.display()
            )));
        }
    }
    let canonical_root = fs::canonicalize(root)?;
    let canonical_file = fs::canonicalize(&current)?;
    if !canonical_file.starts_with(&canonical_root) || !fs::metadata(&canonical_file)?.is_file() {
        return Err(Error::Backend(format!(
            "artifact is not a regular file under staging root: {}",
            relative.display()
        )));
    }
    Ok(canonical_file)
}

struct CappedWriter<'a, W> {
    inner: &'a mut W,
    written: usize,
    exceeded: bool,
    cancellation: &'a CancellationToken,
}

impl<W: Write> Write for CappedWriter<'_, W> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "manifest serialization cancelled",
            ));
        }
        if buffer.len() > MAX_MANIFEST_BYTES - self.written {
            self.exceeded = true;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "encoded manifest exceeds 8 MiB",
            ));
        }
        let written = self.inner.write(buffer)?;
        self.written += written;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "manifest serialization cancelled",
            ));
        }
        self.inner.flush()
    }
}

fn write_manifest(
    directory: &Path,
    manifest: &AssetManifest,
    cancellation: &CancellationToken,
) -> Result<()> {
    cancellation.check()?;
    let path = directory.join(MANIFEST_FILE);
    let mut file = File::options().write(true).create_new(true).open(path)?;
    {
        let mut writer = CappedWriter {
            inner: &mut file,
            written: 0,
            exceeded: false,
            cancellation,
        };
        let serialization = serde_json::to_writer(&mut writer, manifest);
        if cancellation.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if writer.exceeded {
            return Err(Error::Backend(
                "encoded manifest exceeds the 8 MiB size limit".into(),
            ));
        }
        serialization?;
        let newline = writer.write_all(b"\n");
        if cancellation.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if writer.exceeded {
            return Err(Error::Backend(
                "encoded manifest exceeds the 8 MiB size limit".into(),
            ));
        }
        newline?;
        let flush = writer.flush();
        if cancellation.is_cancelled() {
            return Err(Error::Cancelled);
        }
        flush?;
    }
    cancellation.check()?;
    file.sync_all()?;
    Ok(())
}

struct CacheExpectation<'a> {
    key: &'a str,
    recipe_hash: &'a str,
    generator: &'a GeneratorDescriptor,
    seed: Seed,
    formats: &'a [OutputFormat],
    limits: &'a GenerationLimits,
    cancellation: &'a CancellationToken,
}

fn verify_cache(directory: &Path, expected: &CacheExpectation<'_>) -> Result<AssetManifest> {
    let invalid = |message: String| {
        Error::Cache(format!(
            "corrupt cache entry {}: {message}",
            directory.display()
        ))
    };
    let directory_meta = fs::symlink_metadata(directory).map_err(|e| invalid(e.to_string()))?;
    if directory_meta.file_type().is_symlink() || !directory_meta.is_dir() {
        return Err(invalid("cache path is not a directory".into()));
    }
    let manifest_path = directory.join(MANIFEST_FILE);
    let metadata = fs::symlink_metadata(&manifest_path).map_err(|e| invalid(e.to_string()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(invalid("manifest is not a regular file".into()));
    }
    let encoded =
        read_manifest(&manifest_path, expected.cancellation).map_err(|error| match error {
            Error::Cancelled => Error::Cancelled,
            other => invalid(other.to_string()),
        })?;
    let manifest: AssetManifest =
        serde_json::from_slice(&encoded).map_err(|e| invalid(e.to_string()))?;
    if manifest.schema_version != MANIFEST_SCHEMA_VERSION
        || manifest.key != expected.key
        || manifest.recipe_hash != expected.recipe_hash
        || manifest.generator != *expected.generator
        || manifest.seed != expected.seed
    {
        return Err(invalid(
            "manifest identity does not match requested generation".into(),
        ));
    }
    validate_metrics(manifest.metrics, expected.limits)
        .map_err(|error| invalid(error.to_string()))?;
    let expected_formats: BTreeSet<_> = expected.formats.iter().copied().collect();
    let mut covered = BTreeSet::new();
    let mut seen_paths = BTreeSet::new();
    let mut total = 0_u64;
    for artifact in &manifest.artifacts {
        expected.cancellation.check()?;
        if !expected_formats.contains(&artifact.format)
            || !seen_paths.insert(artifact.path.as_path())
        {
            return Err(invalid(
                "artifact format or path is unexpected or duplicated".into(),
            ));
        }
        let path =
            safe_artifact_path(directory, &artifact.path).map_err(|e| invalid(e.to_string()))?;
        let remaining = expected
            .limits
            .max_artifact_bytes
            .checked_sub(total)
            .ok_or_else(|| invalid("artifacts exceed current byte limit".into()))?;
        let (bytes, digest) =
            digest_file(&path, expected.cancellation, remaining).map_err(|error| match error {
                Error::Cancelled => Error::Cancelled,
                other => invalid(other.to_string()),
            })?;
        if bytes == 0 || bytes != artifact.bytes || digest != artifact.blake3 {
            return Err(invalid(format!(
                "artifact {} length or digest mismatch",
                artifact.path.display()
            )));
        }
        total = total
            .checked_add(bytes)
            .ok_or_else(|| invalid("artifact byte count overflow".into()))?;
        if total > expected.limits.max_artifact_bytes {
            return Err(invalid("artifacts exceed current byte limit".into()));
        }
        covered.insert(artifact.format);
    }
    if covered != expected_formats {
        return Err(invalid(
            "manifest does not cover every requested format".into(),
        ));
    }
    Ok(manifest)
}

fn read_manifest(path: &Path, cancellation: &CancellationToken) -> Result<Vec<u8>> {
    cancellation.check()?;
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(Error::Cache("manifest is not a regular file".into()));
    }
    if metadata.len() > MAX_MANIFEST_BYTES as u64 {
        return Err(Error::Cache(
            "encoded manifest exceeds the 8 MiB size limit".into(),
        ));
    }
    let mut file = File::open(path)?;
    let initial_capacity = usize::try_from(metadata.len())
        .map_err(|_| Error::Cache("manifest size exceeds addressable memory".into()))?;
    let mut contents = Vec::with_capacity(initial_capacity);
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        cancellation.check()?;
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        if contents.len() > MAX_MANIFEST_BYTES - read {
            return Err(Error::Cache(
                "encoded manifest exceeds the 8 MiB size limit".into(),
            ));
        }
        contents.extend_from_slice(&buffer[..read]);
    }
    cancellation.check()?;
    Ok(contents)
}

fn publish_unique(staging: tempfile::TempDir, root: &Path, key: &str) -> Result<PathBuf> {
    let staging_path = staging.path().to_path_buf();
    let base = format!(
        "{key}-{}",
        staging_path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("generated")
    );
    let target = root.join(base);
    fs::rename(&staging_path, &target)?;
    let _ = staging.keep();
    Ok(target)
}

fn sync_directory(path: &Path) -> Result<()> {
    File::open(path)?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::{
            Arc, Barrier,
            atomic::{AtomicUsize, Ordering},
        },
        thread,
    };

    use super::*;
    use simforge_core::{ExecutionModel, GenerationOutput, GeometrySource, GeometryStats};

    #[derive(Clone)]
    enum Mode {
        Good,
        ErrorAfterWrite,
        Duplicate,
        Traversal,
        Empty,
        OverLimitMetrics,
        OversizedMetadata,
        ChangeImport(PathBuf),
        Sidecar(PathBuf),
        CancelInput,
        Wait(Arc<Barrier>),
    }

    struct MockGenerator {
        calls: Arc<AtomicUsize>,
        mode: Mode,
    }

    impl Generator for MockGenerator {
        fn descriptor(&self) -> GeneratorDescriptor {
            GeneratorDescriptor {
                id: "mock".into(),
                version: "1".into(),
                formats: vec![OutputFormat::Obj],
                execution: ExecutionModel::InProcess,
            }
        }

        fn generate(&self, request: &GenerationRequest<'_>) -> Result<GenerationOutput> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            fs::write(request.output_dir.join("asset.obj"), b"mesh")?;
            match &self.mode {
                Mode::ErrorAfterWrite => return Err(Error::Backend("mock failure".into())),
                Mode::ChangeImport(path) => fs::write(path, b"changed import")?,
                Mode::Wait(barrier) => {
                    barrier.wait();
                }
                _ => {}
            }
            if matches!(&self.mode, Mode::Empty) {
                return Ok(GenerationOutput {
                    artifacts: Vec::new(),
                    metrics: GeometryStats::default(),
                    metadata: BTreeMap::new(),
                });
            }
            let path = if matches!(&self.mode, Mode::Traversal) {
                PathBuf::from("../escape.obj")
            } else {
                PathBuf::from("asset.obj")
            };
            let metrics = if matches!(&self.mode, Mode::OverLimitMetrics) {
                GeometryStats {
                    vertices: usize::MAX,
                    ..GeometryStats::default()
                }
            } else {
                GeometryStats::default()
            };
            let mut metadata = BTreeMap::new();
            if matches!(&self.mode, Mode::OversizedMetadata) {
                metadata.insert("large".into(), "x".repeat(MAX_MANIFEST_BYTES + 1));
            }
            let mut artifacts = vec![ProducedArtifact {
                path,
                format: OutputFormat::Obj,
            }];
            if matches!(&self.mode, Mode::Duplicate) {
                artifacts.push(artifacts[0].clone());
            }
            Ok(GenerationOutput {
                artifacts,
                metrics,
                metadata,
            })
        }

        fn input_files(&self, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
            let mut paths: Vec<_> = recipe
                .objects
                .iter()
                .filter_map(|object| match &object.geometry {
                    GeometrySource::Import { path } => Some(path.clone()),
                    _ => None,
                })
                .collect();
            if let Mode::Sidecar(path) = &self.mode {
                paths.push(path.clone());
            }
            Ok(paths)
        }

        fn input_files_cancellable(
            &self,
            recipe: &AssetRecipe,
            cancellation: &CancellationToken,
        ) -> Result<Vec<PathBuf>> {
            if matches!(&self.mode, Mode::CancelInput) {
                cancellation.cancel();
            }
            self.input_files(recipe)
        }
    }

    fn engine(mode: Mode, calls: Arc<AtomicUsize>) -> Engine {
        let mut engine = Engine::new();
        engine
            .register(Box::new(MockGenerator { calls, mode }))
            .expect("test operation succeeds");
        engine
    }

    fn recipe() -> AssetRecipe {
        let mut recipe = AssetRecipe::cube("test", [1.0; 3]);
        recipe.generator = "mock".into();
        recipe
    }

    fn options(directory: &Path) -> GenerateOptions {
        GenerateOptions {
            output_dir: directory.to_path_buf(),
            formats: vec![OutputFormat::Obj],
            seed: Seed(4),
            count: 1,
            use_cache: true,
            limits: GenerationLimits::default(),
        }
    }

    fn verification_options() -> VerifyOptions {
        VerifyOptions::default()
    }

    #[test]
    fn delivered_artifact_verification_accepts_directory_manifest_and_multifile_format() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        fs::write(record.directory.join("asset.mtl"), b"materials")
            .expect("test operation succeeds");
        let mut manifest = record.manifest.clone();
        let sidecar = Artifact {
            path: PathBuf::from("asset.mtl"),
            format: OutputFormat::Obj,
            bytes: 9,
            blake3: blake3::hash(b"materials").to_hex().to_string(),
        };
        manifest.artifacts.push(sidecar);
        manifest
            .artifacts
            .sort_by(|left, right| left.path.cmp(&right.path));
        fs::write(
            record.directory.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("test operation succeeds"),
        )
        .expect("test operation succeeds");

        let report = verify_artifacts(&record.directory, &verification_options())
            .expect("test operation succeeds");
        assert_eq!(report.schema_version, 1);
        assert_eq!(
            report.directory,
            fs::canonicalize(&record.directory).expect("test operation succeeds")
        );
        assert_eq!(report.total_bytes, 13);
        assert_eq!(report.manifest.artifacts.len(), 2);
        let from_file = verify_artifacts(
            record.directory.join(MANIFEST_FILE),
            &verification_options(),
        )
        .expect("test operation succeeds");
        assert_eq!(from_file, report);
    }

    #[test]
    fn duplicate_artifact_paths_are_rejected_without_mutation() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let good_engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = good_engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let manifest_path = record.directory.join(MANIFEST_FILE);
        let mut manifest = record.manifest.clone();
        manifest.artifacts.push(manifest.artifacts[0].clone());
        let encoded = serde_json::to_vec(&manifest).expect("test operation succeeds");
        fs::write(&manifest_path, &encoded).expect("test operation succeeds");
        let entries_before = fs::read_dir(&record.directory)
            .expect("test operation succeeds")
            .count();

        assert!(matches!(
            verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::read(&manifest_path).expect("test operation succeeds"),
            encoded
        );

        let expectation = CacheExpectation {
            key: &record.manifest.key,
            recipe_hash: &record.manifest.recipe_hash,
            generator: &record.manifest.generator,
            seed: record.manifest.seed,
            formats: &[OutputFormat::Obj],
            limits: &GenerationLimits::default(),
            cancellation: &CancellationToken::new(),
        };
        assert!(matches!(
            verify_cache(&record.directory, &expectation),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::read_dir(&record.directory)
                .expect("test operation succeeds")
                .count(),
            entries_before
        );

        let generated = engine(Mode::Duplicate, Arc::new(AtomicUsize::new(0)));
        let mut uncached_options = options(tmp.path());
        uncached_options.use_cache = false;
        assert!(matches!(
            generated.generate(&recipe(), &uncached_options),
            Err(Error::Backend(_))
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count(),
            1
        );
    }

    #[test]
    fn delivered_verification_requires_explicit_format_coverage_and_respects_limits() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let mut manifest = record.manifest.clone();
        manifest.generator.formats.push(OutputFormat::Stl);
        fs::write(
            record.directory.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("test operation succeeds"),
        )
        .expect("test operation succeeds");
        let mut options = verification_options();
        options.expected_formats = Some(vec![OutputFormat::Obj, OutputFormat::Stl]);
        assert!(matches!(
            verify_artifacts(&record.directory, &options),
            Err(Error::Cache(_))
        ));
        options.expected_formats = Some(vec![OutputFormat::Obj, OutputFormat::Obj]);
        assert!(matches!(
            verify_artifacts(&record.directory, &options),
            Err(Error::InvalidRecipe(_))
        ));
        options.expected_formats = None;
        options.limits.max_artifact_bytes = 3;
        assert!(matches!(
            verify_artifacts(&record.directory, &options),
            Err(Error::Cache(_))
        ));
    }

    #[test]
    fn delivered_verification_rejects_corruption_and_does_not_modify_files() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let manifest_before =
            fs::read(record.directory.join(MANIFEST_FILE)).expect("test operation succeeds");
        fs::write(record.directory.join("asset.obj"), b"changed").expect("test operation succeeds");
        let artifact_before =
            fs::read(record.directory.join("asset.obj")).expect("test operation succeeds");
        assert!(matches!(
            verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::read(record.directory.join(MANIFEST_FILE)).expect("test operation succeeds"),
            manifest_before
        );
        assert_eq!(
            fs::read(record.directory.join("asset.obj")).expect("test operation succeeds"),
            artifact_before
        );
    }

    #[test]
    fn delivered_verification_rejects_inconsistent_geometry_metrics() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let bounds = Some(simforge_core::Bounds {
            min: [0.0; 3],
            max: [1.0; 3],
        });
        let invalid_metrics = [
            GeometryStats {
                objects: 0,
                vertices: 0,
                triangles: 0,
                bounds,
            },
            GeometryStats {
                objects: 1,
                vertices: 1,
                triangles: 0,
                bounds: None,
            },
            GeometryStats {
                objects: 0,
                vertices: 3,
                triangles: 0,
                bounds,
            },
            GeometryStats {
                objects: 0,
                vertices: 0,
                triangles: 1,
                bounds: None,
            },
        ];
        let manifest_path = record.directory.join(MANIFEST_FILE);
        for metrics in invalid_metrics {
            let mut manifest = record.manifest.clone();
            manifest.metrics = metrics;
            fs::write(
                &manifest_path,
                serde_json::to_vec(&manifest).expect("test operation succeeds"),
            )
            .expect("test operation succeeds");
            assert!(matches!(
                verify_artifacts(&record.directory, &verification_options()),
                Err(Error::Cache(_))
            ));
        }
    }

    #[test]
    fn delivered_verification_accepts_metrics_without_decoding_geometry() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let mut manifest = record.manifest.clone();
        manifest.metrics = GeometryStats {
            objects: 1,
            vertices: 1,
            triangles: 1,
            bounds: Some(simforge_core::Bounds {
                min: [0.0; 3],
                max: [1.0; 3],
            }),
        };
        fs::write(
            record.directory.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("test operation succeeds"),
        )
        .expect("test operation succeeds");
        let report = verify_artifacts(&record.directory, &verification_options())
            .expect("test operation succeeds");
        assert_eq!(report.manifest.metrics, manifest.metrics);
    }

    #[cfg(unix)]
    #[test]
    fn delivered_verification_rejects_symlink_manifest() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        let manifest = record.directory.join(MANIFEST_FILE);
        let backup = record.directory.join("manifest.backup");
        fs::rename(&manifest, &backup).expect("test operation succeeds");
        symlink(&backup, &manifest).expect("test operation succeeds");
        assert!(matches!(
            verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
    }

    #[test]
    fn delivered_verification_preserves_cancellation() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let token = CancellationToken::new();
        token.cancel();
        let before = fs::read_dir(tmp.path())
            .expect("test operation succeeds")
            .count();
        assert!(matches!(
            verify_artifacts_cancellable(tmp.path(), &verification_options(), &token),
            Err(Error::Cancelled)
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count(),
            before
        );
    }

    #[test]
    fn cache_hit_revalidates_artifact_content_and_rejects_corruption() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let options = options(tmp.path());
        let first = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        assert!(!first.cache_hit);
        let hit = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        assert!(hit.cache_hit);
        fs::write(hit.directory.join("asset.obj"), b"tampered").expect("test operation succeeds");
        assert!(matches!(
            engine.generate(&recipe(), &options),
            Err(Error::Cache(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn oversized_sparse_cache_manifest_is_rejected_before_read() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let options = options(tmp.path());
        let record = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        let manifest_path = record.directory.join(MANIFEST_FILE);
        let cancellation = CancellationToken::new();
        cancellation.cancel();
        let expectation = CacheExpectation {
            key: &record.manifest.key,
            recipe_hash: &record.manifest.recipe_hash,
            generator: &record.manifest.generator,
            seed: record.manifest.seed,
            formats: &options.formats,
            limits: &options.limits,
            cancellation: &cancellation,
        };
        assert!(matches!(
            verify_cache(&record.directory, &expectation),
            Err(Error::Cancelled)
        ));
        let file = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&manifest_path)
            .expect("test operation succeeds");
        file.set_len(MAX_MANIFEST_BYTES as u64 + 1)
            .expect("test operation succeeds");
        assert!(matches!(
            engine.generate(&recipe(), &options),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::metadata(manifest_path)
                .expect("test operation succeeds")
                .len(),
            MAX_MANIFEST_BYTES as u64 + 1
        );
    }

    #[test]
    fn oversized_generated_manifest_is_bounded_and_staging_is_cleaned() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let engine = engine(Mode::OversizedMetadata, Arc::new(AtomicUsize::new(0)));
        assert!(matches!(
            engine.generate(&recipe(), &options(tmp.path())),
            Err(Error::Backend(_))
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count(),
            0
        );
    }

    #[test]
    fn failed_generation_and_bad_artifact_paths_leave_no_cache_entry() {
        for mode in [
            Mode::ErrorAfterWrite,
            Mode::Traversal,
            Mode::Empty,
            Mode::OverLimitMetrics,
        ] {
            let tmp = tempfile::tempdir().expect("test operation succeeds");
            let calls = Arc::new(AtomicUsize::new(0));
            let engine = engine(mode, calls);
            assert!(engine.generate(&recipe(), &options(tmp.path())).is_err());
            let entries = fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count();
            assert_eq!(entries, 0);
        }
    }

    #[test]
    fn registration_seed_range_byte_limit_and_cancellation_are_checked() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut duplicate = Engine::new();
        duplicate
            .register(Box::new(MockGenerator {
                calls: Arc::new(AtomicUsize::new(0)),
                mode: Mode::Good,
            }))
            .expect("test operation succeeds");
        assert!(
            duplicate
                .register(Box::new(MockGenerator {
                    calls: Arc::new(AtomicUsize::new(0)),
                    mode: Mode::Good
                }))
                .is_err()
        );
        let mut opts = options(tmp.path());
        opts.seed = Seed(u64::MAX);
        opts.count = 2;
        assert!(engine.generate(&recipe(), &opts).is_err());
        opts = options(tmp.path());
        opts.limits.max_artifact_bytes = 3;
        assert!(engine.generate(&recipe(), &opts).is_err());
        opts = options(tmp.path());
        opts.limits.max_variants = 0;
        assert!(engine.generate(&recipe(), &opts).is_err());
        let token = CancellationToken::new();
        token.cancel();
        assert!(matches!(
            engine.generate_cancellable(&recipe(), &options(tmp.path()), &token),
            Err(Error::Cancelled)
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cancellation_during_input_discovery_prevents_generation_and_publication() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::CancelInput, calls.clone());
        let cancellation = CancellationToken::new();

        assert!(matches!(
            engine.generate_cancellable(&recipe(), &options(tmp.path()), &cancellation),
            Err(Error::Cancelled)
        ));
        assert!(cancellation.is_cancelled());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count(),
            0
        );
    }

    #[test]
    fn no_cache_runs_publish_independent_results() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut options = options(tmp.path());
        options.use_cache = false;
        let first = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        let second = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        assert!(!first.cache_hit && !second.cache_hit);
        assert_ne!(first.directory, second.directory);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn concurrent_cache_publication_converges_without_deleting_winner() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let barrier = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();
        for _ in 0..2 {
            let root = tmp.path().to_path_buf();
            let barrier = barrier.clone();
            workers.push(thread::spawn(move || {
                let calls = Arc::new(AtomicUsize::new(0));
                engine(Mode::Wait(barrier), calls)
                    .generate(&recipe(), &options(&root))
                    .expect("test operation succeeds")
                    .remove(0)
            }));
        }
        let results: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().expect("test operation succeeds"))
            .collect();
        assert_eq!(results[0].directory, results[1].directory);
        assert!(results.iter().any(|record| record.cache_hit));
        let expectation = CacheExpectation {
            key: &results[0].manifest.key,
            recipe_hash: &results[0].manifest.recipe_hash,
            generator: &results[0].manifest.generator,
            seed: results[0].manifest.seed,
            formats: &[OutputFormat::Obj],
            limits: &GenerationLimits::default(),
            cancellation: &CancellationToken::new(),
        };
        let validated =
            verify_cache(&results[0].directory, &expectation).expect("test operation succeeds");
        assert_eq!(validated, results[0].manifest);
    }

    #[cfg(unix)]
    #[test]
    fn artifact_symlink_is_rejected() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let staging = tmp.path().join("stage");
        let outside = tmp.path().join("outside");
        fs::create_dir(&staging).expect("test operation succeeds");
        fs::write(&outside, b"mesh").expect("test operation succeeds");
        symlink(&outside, staging.join("asset.obj")).expect("test operation succeeds");
        assert!(safe_artifact_path(&staging, Path::new("asset.obj")).is_err());
    }

    #[test]
    fn imported_resources_must_remain_unchanged_through_generation() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let source = tmp.path().join("source.bin");
        fs::write(&source, b"original").expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::ChangeImport(source.clone()), calls);
        let mut recipe = recipe();
        recipe.objects[0].geometry = GeometrySource::Import { path: source };
        assert!(matches!(
            engine.generate(&recipe, &options(tmp.path())),
            Err(Error::InvalidRecipe(_))
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("test operation succeeds")
                .count(),
            1
        );
    }

    #[test]
    fn non_regular_import_resources_are_rejected() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut recipe = recipe();
        recipe.objects[0].geometry = GeometrySource::Import {
            path: tmp.path().to_path_buf(),
        };
        assert!(matches!(
            engine.generate(&recipe, &options(tmp.path())),
            Err(Error::Io(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn plugin_extensions_participate_in_cache_identity() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut recipe = recipe();
        recipe
            .extensions
            .insert("mock:quality".into(), serde_json::json!({ "level": 1 }));
        let first = engine
            .generate(&recipe, &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        recipe
            .extensions
            .insert("mock:quality".into(), serde_json::json!({ "level": 2 }));
        let second = engine
            .generate(&recipe, &options(tmp.path()))
            .expect("test operation succeeds")
            .remove(0);
        assert_ne!(first.manifest.key, second.manifest.key);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded() {
        let tmp = tempfile::tempdir().expect("test operation succeeds");
        let sidecar = tmp.path().join("dependency.bin");
        fs::write(&sidecar, b"first").expect("test operation succeeds");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Sidecar(sidecar.clone()), calls.clone());
        let mut options = options(tmp.path());
        options.limits.max_input_bytes = 5;
        let first = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        assert!(!first.cache_hit);
        fs::write(&sidecar, b"other").expect("test operation succeeds");
        let second = engine
            .generate(&recipe(), &options)
            .expect("test operation succeeds")
            .remove(0);
        assert_ne!(first.manifest.key, second.manifest.key);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        fs::write(&sidecar, b"too large").expect("test operation succeeds");
        assert!(engine.generate(&recipe(), &options).is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
