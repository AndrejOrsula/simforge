// Engine implementation and its tests.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::{fmt, result};

use serde::{Deserialize, Serialize};
use simforge_core::{
    Artifact, AssetManifest, AssetRecipe, CancellationToken, Error, GenerationLimits,
    GenerationRequest, Generator, GeneratorDescriptor, OutputFormat, ProducedArtifact, Result,
    Seed,
};

pub(super) const MANIFEST_FILE: &str = "manifest.json";
pub(super) const MANIFEST_SCHEMA_VERSION: u32 = 1;
const GENERATION_BATCH_SCHEMA_VERSION: u32 = 1;
/// Maximum encoded manifest size accepted by cache and delivered-artifact verification.
pub const MAX_MANIFEST_BYTES: usize = 8 * 1024 * 1024;

/// Ordered explicit recipe/seed generation request.
#[non_exhaustive]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationBatch {
    /// Batch schema version. Currently only version 1 is supported.
    pub schema_version: u32,
    /// Ordered recipe and seed pairs to generate.
    pub jobs: Vec<GenerationJob>,
}

impl GenerationBatch {
    /// Create a schema-version 1 batch.
    ///
    /// This constructor does not validate jobs; call [`GenerationBatch::validate`]
    /// before backend construction or generation.
    #[must_use]
    pub fn new(jobs: Vec<GenerationJob>) -> Self {
        Self {
            schema_version: GENERATION_BATCH_SCHEMA_VERSION,
            jobs,
        }
    }

    /// Validate the batch schema, job count, and every embedded recipe.
    ///
    /// This structural preflight does not inspect registered generators, formats,
    /// imports, or output paths, so callers can run it before constructing a backend.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] for an unsupported schema, an empty or
    /// over-limit job list, or any invalid recipe.
    pub fn validate(&self, limits: &GenerationLimits) -> Result<()> {
        if self.schema_version != GENERATION_BATCH_SCHEMA_VERSION {
            return Err(Error::InvalidRecipe(format!(
                "unsupported generation batch schema version {}",
                self.schema_version
            )));
        }
        if self.jobs.is_empty() {
            return Err(Error::InvalidRecipe(
                "generation batch must contain at least one job".into(),
            ));
        }
        if self.jobs.len() > limits.max_variants as usize {
            return Err(Error::InvalidRecipe(format!(
                "requested job count {} exceeds limit {}",
                self.jobs.len(),
                limits.max_variants
            )));
        }
        for job in &self.jobs {
            job.recipe.validate(limits)?;
        }
        Ok(())
    }
}

/// One explicit recipe and seed in a [`GenerationBatch`].
#[non_exhaustive]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationJob {
    /// Recipe evaluated for this job.
    pub recipe: AssetRecipe,
    /// Explicit generation seed for this job.
    pub seed: Seed,
}

impl GenerationJob {
    /// Create a job from its recipe and explicit seed.
    ///
    /// This constructor does not validate the recipe; use
    /// [`GenerationBatch::validate`] or [`AssetRecipe::validate`] before generation.
    #[must_use]
    pub fn new(recipe: AssetRecipe, seed: Seed) -> Self {
        Self { recipe, seed }
    }
}

/// Shared options for ordered recipe/seed batch generation.
///
/// The default output root is `simforge-output`, with GLB output, cache reads
/// enabled, and [`GenerationLimits::default()`]. This options bag intentionally
/// supports struct update syntax from `Default` for caller customization.
#[derive(Clone, Debug)]
pub struct BatchOptions {
    /// Root directory where each job's generated assets are published.
    pub output_dir: PathBuf,
    /// Distinct formats requested from every job's generator.
    pub formats: Vec<OutputFormat>,
    /// Read and populate entries keyed by generation identity when true.
    pub use_cache: bool,
    /// Input, geometry, and artifact bounds for every job.
    pub limits: GenerationLimits,
}

impl Default for BatchOptions {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("simforge-output"),
            formats: vec![OutputFormat::Glb],
            use_cache: true,
            limits: GenerationLimits::default(),
        }
    }
}

/// Result of one explicit batch job, preserving its input index.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationJobResult {
    /// Zero-based index of the job in the submitted batch.
    pub job_index: usize,
    /// Published or cached generation record for this job.
    pub record: GenerationRecord,
}

/// Inputs controlling one batch.
///
/// Defaults match the CLI generation defaults: output root `simforge-output`,
/// GLB format, seed zero, one variant, cache enabled, and
/// [`GenerationLimits::default()`].
///
/// `formats` must be nonempty and contain no duplicates. The seed is incremented
/// by one per variant, and the complete range must fit in `u64`. A zero `count`
/// returns an empty vector after recipe, format, and generator capability
/// validation. `limits` apply to recipe validation, declared inputs, generated
/// metrics, artifact bytes, and variant count. This options bag intentionally
/// supports struct update syntax from `Default` for caller customization.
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

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("simforge-output"),
            formats: vec![OutputFormat::Glb],
            seed: Seed(0),
            count: 1,
            use_cache: true,
            limits: GenerationLimits::default(),
        }
    }
}

fn validate_generator_capabilities(
    mut descriptor: GeneratorDescriptor,
    expected_id: &str,
    formats: &[OutputFormat],
) -> Result<GeneratorDescriptor> {
    descriptor.formats.sort_unstable();
    descriptor.formats.dedup();
    if descriptor.id != expected_id {
        return Err(Error::Backend(format!(
            "registered generator identity changed from {:?} to {:?}",
            expected_id, descriptor.id
        )));
    }
    if let Some(format) = formats
        .iter()
        .find(|format| !descriptor.formats.contains(format))
    {
        return Err(Error::Unsupported(format!(
            "generator {:?} does not support {format:?}",
            descriptor.id
        )));
    }
    Ok(descriptor)
}

/// One completed variant and its verified manifest.
///
/// `cache_hit` is true when this record reuses an existing validated entry,
/// including when another concurrent generation published the winning entry.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationRecord {
    /// Directory containing the generated artifacts and manifest.
    pub directory: PathBuf,
    /// Manifest validated before this record was returned.
    pub manifest: AssetManifest,
    /// Whether a previously published cache entry was reused.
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
    allowed_input_roots: Option<Vec<PathBuf>>,
}

impl fmt::Debug for Engine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let registered_generator_ids: Vec<_> = self.generators.keys().collect();
        formatter
            .debug_struct("Engine")
            .field("registered_generator_ids", &registered_generator_ids)
            .field("allowed_input_roots", &self.allowed_input_roots)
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
            allowed_input_roots: None,
        }
    }

    /// Confine every generator-declared input to one of these directories.
    ///
    /// Roots are canonicalized, resolving symlinks. An empty iterator rejects
    /// every declared input; a new engine is unrestricted. The complete declared
    /// closure is checked before hashing and on input rechecks, for both single
    /// and batch generation, including cache hits. Callers accepting proposals
    /// should pass the same roots used by their proposal policy.
    ///
    /// Discovery may read files before returning their paths. This does not
    /// sandbox trusted generator code or snapshot the filesystem; keep inputs
    /// and directories stable throughout generation.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] if a root cannot be canonicalized or is
    /// not a directory. The previous restriction is preserved on error.
    pub fn restrict_inputs_to_roots<I, P>(&mut self, roots: I) -> Result<()>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let roots = roots
            .into_iter()
            .map(|root| {
                let root = root.as_ref();
                let canonical = root.canonicalize().map_err(|error| {
                    Error::InvalidRecipe(format!(
                        "cannot resolve allowed input root {}: {error}",
                        root.display()
                    ))
                })?;
                if !canonical.is_dir() {
                    return Err(Error::InvalidRecipe(format!(
                        "allowed input root is not a directory: {}",
                        root.display()
                    )));
                }
                Ok(canonical)
            })
            .collect::<Result<Vec<_>>>()?;
        self.allowed_input_roots = Some(roots);
        Ok(())
    }

    /// Return canonical allowed input directories, or `None` when unrestricted.
    #[must_use]
    pub fn allowed_input_roots(&self) -> Option<&[PathBuf]> {
        self.allowed_input_roots.as_deref()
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

    /// Generate ordered recipe/seed jobs using the engine's existing per-job
    /// staging, cache, input identity, and publication behavior.
    ///
    /// # Errors
    ///
    /// Returns validation, unsupported-generator/format, I/O, backend, cache,
    /// or cancellation errors encountered while generating the jobs.
    pub fn generate_batch(
        &self,
        batch: &GenerationBatch,
        options: &BatchOptions,
    ) -> Result<Vec<GenerationJobResult>> {
        self.generate_batch_cancellable(batch, options, &CancellationToken::new())
    }

    /// Cancellable form of [`Engine::generate_batch`]. All jobs are structurally
    /// validated and checked against registered generator capabilities before
    /// output-root work begins. Jobs then run sequentially on the caller thread.
    /// A later input-discovery, backend, or cancellation error can leave prior
    /// job outputs published; the batch is not atomic and never removes them.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] for invalid batch, recipes, or formats;
    /// [`Error::Unsupported`] for unregistered generators or unsupported formats;
    /// and propagates I/O, backend, cache, or cancellation errors from generation.
    pub fn generate_batch_cancellable(
        &self,
        batch: &GenerationBatch,
        options: &BatchOptions,
        cancellation: &CancellationToken,
    ) -> Result<Vec<GenerationJobResult>> {
        self.admit_batch(batch, options, cancellation)?;
        cancellation.check()?;
        let mut results = Vec::new();
        results.try_reserve(batch.jobs.len()).map_err(|_| {
            Error::InvalidRecipe("generation job count exceeds available memory".into())
        })?;
        for (job_index, job) in batch.jobs.iter().enumerate() {
            cancellation.check()?;
            let record = self.generate_job(job, options, cancellation)?;
            results.push(GenerationJobResult { job_index, record });
        }
        Ok(results)
    }

    /// Validate the complete batch and every job's generator before `generate` can
    /// create the output root, discover imports, or invoke a backend for the first job.
    fn admit_batch(
        &self,
        batch: &GenerationBatch,
        options: &BatchOptions,
        cancellation: &CancellationToken,
    ) -> Result<()> {
        batch.validate(&options.limits)?;
        validate_formats(&options.formats)?;
        for job in &batch.jobs {
            cancellation.check()?;
            self.resolve(&job.recipe.generator, &options.formats)?;
        }
        Ok(())
    }

    /// Generate one batch job as a single-variant request.
    fn generate_job(
        &self,
        job: &GenerationJob,
        options: &BatchOptions,
        cancellation: &CancellationToken,
    ) -> Result<GenerationRecord> {
        let single_options = GenerateOptions {
            output_dir: options.output_dir.clone(),
            formats: options.formats.clone(),
            seed: job.seed,
            count: 1,
            use_cache: options.use_cache,
            limits: options.limits.clone(),
        };
        self.generate_cancellable(&job.recipe, &single_options, cancellation)?
            .pop()
            .ok_or_else(|| Error::Backend("single-variant generation returned no record".into()))
    }

    /// The registered generator `id` and its normalized descriptor, which must
    /// advertise every requested format.
    fn resolve(
        &self,
        id: &str,
        formats: &[OutputFormat],
    ) -> Result<(&dyn Generator, GeneratorDescriptor)> {
        let generator = self
            .generators
            .get(id)
            .ok_or_else(|| Error::Unsupported(format!("generator {id:?} is not registered")))?;
        let descriptor = validate_generator_capabilities(generator.descriptor(), id, formats)?;
        Ok((generator.as_ref(), descriptor))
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
    pub fn generate_cancellable(
        &self,
        recipe: &AssetRecipe,
        options: &GenerateOptions,
        cancellation: &CancellationToken,
    ) -> Result<Vec<GenerationRecord>> {
        recipe.validate(&options.limits)?;
        validate_formats(&options.formats)?;
        let (generator, descriptor) = self.resolve(&recipe.generator, &options.formats)?;
        if options.count == 0 {
            return Ok(Vec::new());
        }
        validate_variant_range(options)?;
        let output_root = prepare_output_root(&options.output_dir, cancellation)?;
        let imports = collect_imports(
            generator,
            recipe,
            options.limits.max_input_bytes,
            self.allowed_input_roots(),
            cancellation,
        )?;
        let recipe_hash = recipe.canonical_hash()?;
        let mut formats = options.formats.clone();
        formats.sort_unstable();
        VariantRun {
            generator,
            recipe,
            descriptor: &descriptor,
            recipe_hash: &recipe_hash,
            formats: &formats,
            options,
            imports: &imports,
            allowed_roots: self.allowed_input_roots(),
            output_root: &output_root,
            cancellation,
        }
        .variants()
    }
}

/// Reject a variant count above the limit or a seed range that overflows.
fn validate_variant_range(options: &GenerateOptions) -> Result<()> {
    if options.count > options.limits.max_variants {
        return Err(Error::InvalidRecipe(format!(
            "requested variant count {} exceeds limit {}",
            options.count, options.limits.max_variants
        )));
    }
    let last_offset = u64::from(options.count.saturating_sub(1));
    options.seed.checked_add(last_offset)?;
    Ok(())
}

/// Create the output root when missing and resolve it.
fn prepare_output_root(output_dir: &Path, cancellation: &CancellationToken) -> Result<PathBuf> {
    cancellation.check()?;
    fs::create_dir_all(output_dir)?;
    Ok(fs::canonicalize(output_dir)?)
}

/// What every variant of one admitted `generate` call shares.
struct VariantRun<'run> {
    generator: &'run dyn Generator,
    recipe: &'run AssetRecipe,
    descriptor: &'run GeneratorDescriptor,
    recipe_hash: &'run str,
    /// Requested formats, sorted.
    formats: &'run [OutputFormat],
    options: &'run GenerateOptions,
    /// Declared inputs as hashed before the first variant.
    imports: &'run [ImportIdentity],
    allowed_roots: Option<&'run [PathBuf]>,
    /// Canonical output root.
    output_root: &'run Path,
    cancellation: &'run CancellationToken,
}

impl VariantRun<'_> {
    /// Generate or reuse every requested variant in seed order. A published variant
    /// stays published when a later one fails.
    fn variants(&self) -> Result<Vec<GenerationRecord>> {
        let mut records = Vec::new();
        records
            .try_reserve(self.options.count as usize)
            .map_err(|_| {
                Error::InvalidRecipe("generation count exceeds available memory".into())
            })?;
        for offset in 0..self.options.count {
            records.push(self.variant(offset)?);
        }
        Ok(records)
    }

    /// One variant: a verified cache entry when allowed and present, else a new
    /// generation staged, checked and published.
    fn variant(&self, offset: u32) -> Result<GenerationRecord> {
        self.cancellation.check()?;
        let seed = self.options.seed.checked_add(u64::from(offset))?;
        let identity = CacheIdentity {
            recipe: self.recipe,
            generator: self.descriptor,
            seed,
            formats: self.formats,
            limits: &self.options.limits,
            imports: self.imports,
        };
        let key = simforge_core::canonical_hash("simforge.engine.cache", 1, &identity)?;
        let target = self.output_root.join(&key);
        if let Some(manifest) = self.cached(&target, &key, seed)? {
            return Ok(GenerationRecord {
                directory: target,
                manifest,
                cache_hit: true,
            });
        }
        let (staging, manifest) = self.stage(&key, seed)?;
        if self.options.use_cache {
            self.publish_cached(staging, manifest, target, &key, seed)
        } else {
            self.publish_unique(staging, manifest, &key)
        }
    }

    /// The verified manifest of the cache entry at `target`, or `None` when the
    /// cache is off or holds no entry. Any other entry state is an error.
    fn cached(&self, target: &Path, key: &str, seed: Seed) -> Result<Option<AssetManifest>> {
        if !self.options.use_cache {
            return Ok(None);
        }
        match fs::symlink_metadata(target) {
            Ok(_) => self.cache_hit(target, key, seed).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Error::Cache(format!(
                "could not inspect cache path {}: {error}",
                target.display()
            ))),
        }
    }

    /// Verify the entry at `target` against this request, then recheck the inputs.
    fn cache_hit(&self, target: &Path, key: &str, seed: Seed) -> Result<AssetManifest> {
        let expectation = CacheExpectation {
            key,
            recipe_hash: self.recipe_hash,
            generator: self.descriptor,
            seed,
            formats: self.formats,
            limits: &self.options.limits,
            cancellation: self.cancellation,
        };
        let manifest = verify_cache(target, &expectation)?;
        self.recheck_inputs()?;
        Ok(manifest)
    }

    /// Fail when a declared input differs from what was hashed for the cache key.
    fn recheck_inputs(&self) -> Result<()> {
        ensure_inputs_unchanged(
            self.generator,
            self.recipe,
            self.imports,
            self.options.limits.max_input_bytes,
            self.allowed_roots,
            self.cancellation,
        )
    }

    /// Generate one variant into a fresh staging directory and write its manifest
    /// there. Dropping the directory on an error removes the partial output.
    fn stage(&self, key: &str, seed: Seed) -> Result<(tempfile::TempDir, AssetManifest)> {
        let staging = tempfile::Builder::new()
            .prefix(".simforge-stage-")
            .tempdir_in(self.output_root)?;
        let manifest = self.generate_into(staging.path(), key, seed)?;
        write_manifest(staging.path(), &manifest, self.cancellation)?;
        self.cancellation.check()?;
        self.recheck_inputs()?;
        Ok((staging, manifest))
    }

    /// Run the generator in `staging` and describe its checked output.
    fn generate_into(&self, staging: &Path, key: &str, seed: Seed) -> Result<AssetManifest> {
        let limits = &self.options.limits;
        let generated = self.generator.generate(&GenerationRequest::new(
            self.recipe,
            staging,
            self.formats,
            seed,
            limits,
            self.cancellation,
        ))?;
        self.cancellation.check()?;
        self.recheck_inputs()?;
        validate_metrics(generated.metrics, limits)?;
        let artifacts = collect_artifacts(
            staging,
            &generated.artifacts,
            self.formats,
            limits.max_artifact_bytes,
            self.cancellation,
        )?;
        let mut manifest = AssetManifest::new(
            key.to_owned(),
            self.recipe_hash.to_owned(),
            self.descriptor.clone(),
            seed,
            artifacts,
            generated.metrics,
        );
        debug_assert_eq!(
            manifest.schema_version, MANIFEST_SCHEMA_VERSION,
            "new manifests carry the current schema version"
        );
        manifest.metadata = generated.metadata;
        Ok(manifest)
    }

    /// Publish staged output at its cache key. When another writer published the
    /// key first, the staged output is dropped and the winner is verified and returned.
    fn publish_cached(
        &self,
        staging: tempfile::TempDir,
        manifest: AssetManifest,
        target: PathBuf,
        key: &str,
        seed: Seed,
    ) -> Result<GenerationRecord> {
        match fs::rename(staging.path(), &target) {
            Ok(()) => {
                // Prevent TempDir cleanup from touching the renamed directory.
                let _ = staging.keep();
                sync_published_directory(self.output_root, &target)?;
                Ok(GenerationRecord {
                    directory: target,
                    manifest,
                    cache_hit: false,
                })
            }
            Err(_error) if target.exists() => {
                drop(staging);
                let winner = self.cache_hit(&target, key, seed)?;
                Ok(GenerationRecord {
                    directory: target,
                    manifest: winner,
                    cache_hit: true,
                })
            }
            Err(error) => Err(Error::Io(error)),
        }
    }

    /// Publish staged output in a directory of its own, never reusing an entry.
    fn publish_unique(
        &self,
        staging: tempfile::TempDir,
        manifest: AssetManifest,
        key: &str,
    ) -> Result<GenerationRecord> {
        let published = publish_unique(staging, self.output_root, key)?;
        sync_published_directory(self.output_root, &published)?;
        Ok(GenerationRecord {
            directory: published,
            manifest,
            cache_hit: false,
        })
    }
}

#[derive(Serialize)]
struct CacheIdentity<'request> {
    recipe: &'request AssetRecipe,
    generator: &'request GeneratorDescriptor,
    seed: Seed,
    formats: &'request [OutputFormat],
    limits: &'request GenerationLimits,
    imports: &'request [ImportIdentity],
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
    allowed_roots: Option<&[PathBuf]>,
    cancellation: &CancellationToken,
) -> Result<Vec<ImportIdentity>> {
    let mut paths = generator.input_files_cancellable(recipe, cancellation)?;
    cancellation.check()?;
    paths.sort();
    paths.dedup();
    let mut imports = Vec::new();
    let mut budget = ByteBudget::new(max_bytes);
    for path in paths {
        cancellation.check()?;
        let canonical_path = fs::canonicalize(&path)?;
        require_allowed_root(&canonical_path, allowed_roots)?;
        let digest = budget.digest(&canonical_path, cancellation)?;
        imports.push(ImportIdentity {
            path,
            canonical_path,
            bytes: digest.bytes,
            blake3: digest.blake3,
        });
    }
    Ok(imports)
}

/// Reject a canonical declared input outside every allowed root; `None` allows all.
fn require_allowed_root(canonical_path: &Path, allowed_roots: Option<&[PathBuf]>) -> Result<()> {
    if allowed_roots.is_some_and(|roots| !roots.iter().any(|root| canonical_path.starts_with(root)))
    {
        return Err(Error::InvalidRecipe(format!(
            "declared input is outside allowed input roots: {}",
            canonical_path.display()
        )));
    }
    Ok(())
}

fn ensure_inputs_unchanged(
    generator: &dyn Generator,
    recipe: &AssetRecipe,
    expected: &[ImportIdentity],
    max_bytes: u64,
    allowed_roots: Option<&[PathBuf]>,
    cancellation: &CancellationToken,
) -> Result<()> {
    let current = collect_imports(generator, recipe, max_bytes, allowed_roots, cancellation)?;
    if current != expected {
        return Err(Error::InvalidRecipe(
            "declared input paths or resource contents changed during generation".into(),
        ));
    }
    Ok(())
}

pub(super) struct FileDigest {
    pub(super) bytes: u64,
    pub(super) blake3: String,
}

impl FileDigest {
    /// Whether a nonempty file has the length and digest its manifest entry records.
    pub(super) fn matches(&self, artifact: &Artifact) -> bool {
        self.bytes != 0 && self.bytes == artifact.bytes && self.blake3 == artifact.blake3
    }
}

/// Bytes of the files digested so far under one cap.
pub(super) struct ByteBudget {
    max: u64,
    used: u64,
}

impl ByteBudget {
    pub(super) const fn new(max: u64) -> Self {
        Self { max, used: 0 }
    }

    /// Digest a file that must fit the bytes left. [`digest_file`] rejects a file
    /// longer than it is allowed, so `used` never passes `max`.
    pub(super) fn digest(
        &mut self,
        path: &Path,
        cancellation: &CancellationToken,
    ) -> Result<FileDigest> {
        let digest = digest_file(path, cancellation, self.max.saturating_sub(self.used))?;
        self.used = self.used.saturating_add(digest.bytes);
        Ok(digest)
    }

    pub(super) const fn used(&self) -> u64 {
        self.used
    }
}

/// Keep cancellation as it is and wrap every other error.
pub(super) fn keep_cancelled(error: Error, wrap: impl FnOnce(Error) -> Error) -> Error {
    match error {
        Error::Cancelled => Error::Cancelled,
        other => wrap(other),
    }
}

/// Whether `lstat` metadata describes a directory itself, not a symlink to one.
pub(super) fn is_real_dir(metadata: &Metadata) -> bool {
    !metadata.file_type().is_symlink() && metadata.is_dir()
}

/// Whether `lstat` metadata describes a regular file itself, not a symlink to one.
pub(super) fn is_real_file(metadata: &Metadata) -> bool {
    !metadata.file_type().is_symlink() && metadata.is_file()
}

/// Read the next chunk, checking for cancellation first; zero means end of file.
fn read_chunk(
    file: &mut impl Read,
    buffer: &mut [u8],
    cancellation: &CancellationToken,
) -> Result<usize> {
    cancellation.check()?;
    Ok(file.read(buffer)?)
}

fn exceeds_byte_limit(path: &Path, max_bytes: u64) -> Error {
    Error::InvalidRecipe(format!(
        "file {} exceeds byte limit {max_bytes}",
        path.display()
    ))
}

/// Open a regular file whose recorded length fits `max_bytes`.
fn open_regular_within(path: &Path, max_bytes: u64) -> Result<File> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(Error::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("expected a regular file at {}", path.display()),
        )));
    }
    if metadata.len() > max_bytes {
        return Err(exceeds_byte_limit(path, max_bytes));
    }
    Ok(File::open(path)?)
}

/// Length and BLAKE3 digest of a regular file of at most `max_bytes`, counting the
/// bytes actually read, so a file that grows past the cap while read is rejected.
pub(super) fn digest_file(
    path: &Path,
    cancellation: &CancellationToken,
    max_bytes: u64,
) -> Result<FileDigest> {
    cancellation.check()?;
    let mut file = open_regular_within(path, max_bytes)?;
    let mut hasher = blake3::Hasher::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = read_chunk(&mut file, &mut buffer, cancellation)?;
        if read == 0 {
            break;
        }
        bytes = bytes
            .checked_add(read as u64)
            .filter(|total| *total <= max_bytes)
            .ok_or_else(|| exceeds_byte_limit(path, max_bytes))?;
        hasher.update(&buffer[..read]);
    }
    Ok(FileDigest {
        bytes,
        blake3: hasher.finalize().to_hex().to_string(),
    })
}

pub(super) fn validate_formats(formats: &[OutputFormat]) -> Result<()> {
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

pub(super) fn validate_metrics(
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
    if !metrics_are_consistent(metrics) {
        return Err(Error::Backend(
            "generator returned inconsistent geometry counts and bounds".into(),
        ));
    }
    Ok(())
}

/// Whether the counts and bounds describe one geometry: bounds exactly when there are
/// vertices, an object for any vertex and a vertex for any triangle.
fn metrics_are_consistent(metrics: simforge_core::GeometryStats) -> bool {
    (metrics.vertices > 0) == metrics.bounds.is_some()
        && (metrics.vertices == 0 || metrics.objects > 0)
        && (metrics.triangles == 0 || metrics.vertices > 0)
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
    let mut budget = ByteBudget::new(max_bytes);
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
        artifacts.push(describe_artifact(&path, item, &mut budget, cancellation)?);
        covered.insert(item.format);
    }
    if covered != expected {
        return Err(Error::Backend(format!(
            "generator output formats {covered:?} do not cover requested formats {expected:?}"
        )));
    }
    artifacts.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(artifacts)
}

/// The manifest entry of one produced file, which must be nonempty and fit the budget.
fn describe_artifact(
    path: &Path,
    item: &ProducedArtifact,
    budget: &mut ByteBudget,
    cancellation: &CancellationToken,
) -> Result<Artifact> {
    let digest = budget.digest(path, cancellation)?;
    if digest.bytes == 0 {
        return Err(Error::Backend(format!(
            "generator produced empty artifact {}",
            item.path.display()
        )));
    }
    Ok(Artifact::new(
        item.path.clone(),
        item.format,
        digest.bytes,
        digest.blake3,
    ))
}

/// Whether a path is nonempty, relative and made of plain names only.
fn is_confined_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

/// Join a confined relative path to `root`, refusing a symlink at any component.
fn join_without_symlinks(root: &Path, relative: &Path) -> Result<PathBuf> {
    let mut current = root.to_path_buf();
    for component in relative.components() {
        current.push(component);
        if fs::symlink_metadata(&current)?.file_type().is_symlink() {
            return Err(Error::Backend(format!(
                "artifact path contains a symlink: {}",
                relative.display()
            )));
        }
    }
    Ok(current)
}

pub(super) fn safe_artifact_path(root: &Path, relative: &Path) -> Result<PathBuf> {
    if !is_confined_relative(relative) {
        return Err(Error::Backend(format!(
            "artifact path is not a confined relative path: {}",
            relative.display()
        )));
    }
    let joined = join_without_symlinks(root, relative)?;
    let canonical_root = fs::canonicalize(root)?;
    let canonical_file = fs::canonicalize(&joined)?;
    if !canonical_file.starts_with(&canonical_root) || !fs::metadata(&canonical_file)?.is_file() {
        return Err(Error::Backend(format!(
            "artifact is not a regular file under staging root: {}",
            relative.display()
        )));
    }
    Ok(canonical_file)
}

struct CappedWriter<'writer, W> {
    inner: &'writer mut W,
    written: usize,
    exceeded: bool,
    cancellation: &'writer CancellationToken,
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

/// The outcome of one manifest write step. Cancellation and the size cap outrank the
/// I/O error by which the capped writer reported them.
fn settle<T, E: Into<Error>>(
    step: result::Result<T, E>,
    exceeded: bool,
    cancellation: &CancellationToken,
) -> Result<T> {
    if cancellation.is_cancelled() {
        return Err(Error::Cancelled);
    }
    if exceeded {
        return Err(Error::Backend(
            "encoded manifest exceeds the 8 MiB size limit".into(),
        ));
    }
    step.map_err(Into::into)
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
        settle(serialization, writer.exceeded, cancellation)?;
        let newline = writer.write_all(b"\n");
        settle(newline, writer.exceeded, cancellation)?;
        let flush = writer.flush();
        settle(flush, writer.exceeded, cancellation)?;
    }
    cancellation.check()?;
    file.sync_all()?;
    Ok(())
}

struct CacheExpectation<'request> {
    key: &'request str,
    recipe_hash: &'request str,
    generator: &'request GeneratorDescriptor,
    seed: Seed,
    formats: &'request [OutputFormat],
    limits: &'request GenerationLimits,
    cancellation: &'request CancellationToken,
}

fn verify_cache(directory: &Path, expected: &CacheExpectation<'_>) -> Result<AssetManifest> {
    let invalid = |message: String| {
        Error::Cache(format!(
            "corrupt cache entry {}: {message}",
            directory.display()
        ))
    };
    let manifest = read_cache_manifest(directory, expected.cancellation, &invalid)?;
    if !cache_identity_matches(&manifest, expected) {
        return Err(invalid(
            "manifest identity does not match requested generation".into(),
        ));
    }
    validate_metrics(manifest.metrics, expected.limits)
        .map_err(|error| invalid(error.to_string()))?;
    let requested: BTreeSet<_> = expected.formats.iter().copied().collect();
    let covered = verify_cached_artifacts(directory, &manifest, &requested, expected, &invalid)?;
    if covered != requested {
        return Err(invalid(
            "manifest does not cover every requested format".into(),
        ));
    }
    Ok(manifest)
}

/// Parse the manifest of a cache entry that must be a real directory holding a
/// regular `manifest.json`.
fn read_cache_manifest(
    directory: &Path,
    cancellation: &CancellationToken,
    invalid: &dyn Fn(String) -> Error,
) -> Result<AssetManifest> {
    let inspect = |path: &Path| fs::symlink_metadata(path).map_err(|e| invalid(e.to_string()));
    if !is_real_dir(&inspect(directory)?) {
        return Err(invalid("cache path is not a directory".into()));
    }
    let manifest_path = directory.join(MANIFEST_FILE);
    if !is_real_file(&inspect(&manifest_path)?) {
        return Err(invalid("manifest is not a regular file".into()));
    }
    let encoded = read_manifest(&manifest_path, cancellation)
        .map_err(|error| keep_cancelled(error, |other| invalid(other.to_string())))?;
    serde_json::from_slice(&encoded).map_err(|e| invalid(e.to_string()))
}

/// Whether a cached manifest was written for exactly this request.
fn cache_identity_matches(manifest: &AssetManifest, expected: &CacheExpectation<'_>) -> bool {
    manifest.schema_version == MANIFEST_SCHEMA_VERSION
        && manifest.key == expected.key
        && manifest.recipe_hash == expected.recipe_hash
        && manifest.generator == *expected.generator
        && manifest.seed == expected.seed
}

/// Recheck every cached artifact's path, length and digest under the current byte
/// limit, and return the formats they cover.
fn verify_cached_artifacts(
    directory: &Path,
    manifest: &AssetManifest,
    requested: &BTreeSet<OutputFormat>,
    expected: &CacheExpectation<'_>,
    invalid: &dyn Fn(String) -> Error,
) -> Result<BTreeSet<OutputFormat>> {
    let mut covered = BTreeSet::new();
    let mut seen_paths = BTreeSet::new();
    let mut budget = ByteBudget::new(expected.limits.max_artifact_bytes);
    for artifact in &manifest.artifacts {
        expected.cancellation.check()?;
        if !requested.contains(&artifact.format) || !seen_paths.insert(artifact.path.as_path()) {
            return Err(invalid(
                "artifact format or path is unexpected or duplicated".into(),
            ));
        }
        let path =
            safe_artifact_path(directory, &artifact.path).map_err(|e| invalid(e.to_string()))?;
        let digest = budget
            .digest(&path, expected.cancellation)
            .map_err(|error| keep_cancelled(error, |other| invalid(other.to_string())))?;
        if !digest.matches(artifact) {
            return Err(invalid(format!(
                "artifact {} length or digest mismatch",
                artifact.path.display()
            )));
        }
        covered.insert(artifact.format);
    }
    Ok(covered)
}

/// Open a regular manifest file within the size cap, with its recorded length.
fn open_manifest(path: &Path) -> Result<(File, usize)> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(Error::Cache("manifest is not a regular file".into()));
    }
    if metadata.len() > MAX_MANIFEST_BYTES as u64 {
        return Err(Error::Cache(
            "encoded manifest exceeds the 8 MiB size limit".into(),
        ));
    }
    let length = usize::try_from(metadata.len())
        .map_err(|_| Error::Cache("manifest size exceeds addressable memory".into()))?;
    Ok((File::open(path)?, length))
}

pub(super) fn read_manifest(path: &Path, cancellation: &CancellationToken) -> Result<Vec<u8>> {
    cancellation.check()?;
    let (mut file, recorded_length) = open_manifest(path)?;
    let contents = read_capped(&mut file, recorded_length, cancellation)?;
    cancellation.check()?;
    Ok(contents)
}

/// Read to the end, rejecting more than [`MAX_MANIFEST_BYTES`] whatever length was
/// recorded when the file was opened.
fn read_capped(
    reader: &mut impl Read,
    recorded_length: usize,
    cancellation: &CancellationToken,
) -> Result<Vec<u8>> {
    let mut contents = Vec::with_capacity(recorded_length);
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = read_chunk(reader, &mut buffer, cancellation)?;
        if read == 0 {
            return Ok(contents);
        }
        if contents.len() > MAX_MANIFEST_BYTES - read {
            return Err(Error::Cache(
                "encoded manifest exceeds the 8 MiB size limit".into(),
            ));
        }
        contents.extend_from_slice(&buffer[..read]);
    }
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

fn sync_published_directory(output_root: &Path, published: &Path) -> Result<()> {
    sync_directory(output_root).map_err(|error| match error {
        Error::Io(error) => Error::Io(io::Error::new(
            error.kind(),
            format!(
                "published output at {} but failed to sync output directory: {error}",
                published.display()
            ),
        )),
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use crate::VerifyOptions;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};
    use std::{fs, thread};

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
        Metrics(GeometryStats),
        OversizedMetadata,
        ChangeImport(PathBuf),
        Sidecar(PathBuf),
        CancelInput,
        CancelPreflight {
            token: Arc<CancellationToken>,
            descriptor_calls: Arc<AtomicUsize>,
        },
        Wait(Arc<Barrier>),
    }

    struct MockGenerator {
        calls: Arc<AtomicUsize>,
        mode: Mode,
    }

    impl Generator for MockGenerator {
        fn descriptor(&self) -> GeneratorDescriptor {
            if let Mode::CancelPreflight {
                token,
                descriptor_calls,
            } = &self.mode
                && descriptor_calls.fetch_add(1, Ordering::SeqCst) == 1
            {
                token.cancel();
            }
            GeneratorDescriptor::new(
                "mock",
                "1",
                vec![OutputFormat::Obj],
                ExecutionModel::InProcess,
            )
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
                return Ok(GenerationOutput::new(Vec::new(), GeometryStats::default()));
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
            } else if let Mode::Metrics(metrics) = &self.mode {
                *metrics
            } else {
                GeometryStats::default()
            };
            let mut metadata = BTreeMap::new();
            if matches!(&self.mode, Mode::OversizedMetadata) {
                metadata.insert("large".into(), "x".repeat(MAX_MANIFEST_BYTES + 1));
            }
            let mut artifacts = vec![ProducedArtifact::new(path, OutputFormat::Obj)];
            if matches!(&self.mode, Mode::Duplicate) {
                artifacts.push(artifacts[0].clone());
            }
            let mut output = GenerationOutput::new(artifacts, metrics);
            output.metadata = metadata;
            Ok(output)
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
            .expect("register mock generator in engine setup");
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
    fn input_roots_reject_outside_declared_sidecars_before_generation() {
        let root = tempfile::tempdir().expect("allowed input root");
        let outside = tempfile::tempdir().expect("outside input root");
        let input = outside.path().join("sidecar.bin");
        fs::write(&input, b"outside").expect("write sidecar");
        let calls = Arc::new(AtomicUsize::new(0));
        let mut engine = engine(Mode::Sidecar(input.clone()), calls.clone());
        engine
            .restrict_inputs_to_roots([root.path()])
            .expect("restrict input roots");
        let error = engine
            .generate(&recipe(), &options(&root.path().join("output")))
            .expect_err("outside sidecar must be rejected");
        assert!(
            matches!(error, Error::InvalidRecipe(ref message) if message.contains(&input.display().to_string()))
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn input_roots_accept_inside_inputs_and_recheck_cached_and_batch_jobs() {
        let root = tempfile::tempdir().expect("allowed input root");
        let input = root.path().join("sidecar.bin");
        fs::write(&input, b"inside").expect("write sidecar");
        let calls = Arc::new(AtomicUsize::new(0));
        let mut engine = engine(Mode::Sidecar(input), calls.clone());
        engine
            .restrict_inputs_to_roots([root.path().join(".")])
            .expect("restrict input roots");
        assert_eq!(
            engine.allowed_input_roots(),
            Some([root.path().canonicalize().expect("canonical root")].as_slice())
        );
        let options = options(&root.path().join("output"));
        let first = engine.generate(&recipe(), &options).expect("generate");
        assert_eq!(first.len(), 1);
        assert!(first[0].directory.join("asset.obj").is_file());
        let cached = engine.generate(&recipe(), &options).expect("cache hit");
        assert!(cached[0].cache_hit);
        let batch = GenerationBatch::new(vec![GenerationJob::new(recipe(), options.seed)]);
        let batch_options = BatchOptions {
            output_dir: options.output_dir,
            formats: options.formats,
            ..BatchOptions::default()
        };
        let records = engine
            .generate_batch(&batch, &batch_options)
            .expect("batch");
        assert_eq!(records.len(), 1);
        assert!(records[0].record.cache_hit);
        engine
            .restrict_inputs_to_roots(Vec::<PathBuf>::new())
            .expect("deny every input");
        assert!(matches!(
            engine.generate_batch(&batch, &batch_options),
            Err(Error::InvalidRecipe(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[cfg(unix)]
    #[test]
    fn input_roots_reject_symlinks_to_outside_files() {
        use std::os::unix::fs as unix_fs;

        let root = tempfile::tempdir().expect("allowed input root");
        let outside = tempfile::tempdir().expect("outside input root");
        let target = outside.path().join("target.bin");
        fs::write(&target, b"outside").expect("write symlink target");
        let link = root.path().join("sidecar.bin");
        unix_fs::symlink(&target, &link).expect("create input symlink");
        let calls = Arc::new(AtomicUsize::new(0));
        let mut engine = engine(Mode::Sidecar(link), calls.clone());
        engine
            .restrict_inputs_to_roots([root.path()])
            .expect("restrict input roots");
        assert!(matches!(
            engine.generate(&recipe(), &options(&root.path().join("output"))),
            Err(Error::InvalidRecipe(ref message)) if message.contains(&target.display().to_string())
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn invalid_input_roots_preserve_the_previous_restriction() {
        let root = tempfile::tempdir().expect("allowed input root");
        let file = root.path().join("file.bin");
        fs::write(&file, b"file").expect("write file root");
        let mut engine = Engine::new();
        assert_eq!(engine.allowed_input_roots(), None);
        engine
            .restrict_inputs_to_roots([root.path()])
            .expect("restrict input roots");
        let expected = engine.allowed_input_roots().expect("set roots").to_vec();
        for invalid in [file, root.path().join("missing")] {
            assert!(matches!(
                engine.restrict_inputs_to_roots([root.path().to_path_buf(), invalid]),
                Err(Error::InvalidRecipe(_))
            ));
            assert_eq!(engine.allowed_input_roots(), Some(expected.as_slice()));
        }
        assert!(format!("{engine:?}").contains("allowed_input_roots"));
    }

    #[test]
    fn empty_input_roots_deny_declared_inputs_but_allow_input_free_generation() {
        let root = tempfile::tempdir().expect("input directory");
        let input = root.path().join("sidecar.bin");
        fs::write(&input, b"input").expect("write sidecar");
        let calls = Arc::new(AtomicUsize::new(0));
        let mut restricted = engine(Mode::Sidecar(input), calls.clone());
        restricted
            .restrict_inputs_to_roots(Vec::<PathBuf>::new())
            .expect("set empty roots");
        assert_eq!(restricted.allowed_input_roots(), Some([].as_slice()));
        assert!(matches!(
            restricted.generate(&recipe(), &options(&root.path().join("denied"))),
            Err(Error::InvalidRecipe(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        let mut input_free = engine(Mode::Good, calls.clone());
        input_free
            .restrict_inputs_to_roots(Vec::<PathBuf>::new())
            .expect("set empty roots");
        let records = input_free
            .generate(&recipe(), &options(&root.path().join("allowed")))
            .expect("input-free generation");
        assert_eq!(records.len(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn default_engine_leaves_declared_inputs_unrestricted() {
        let root = tempfile::tempdir().expect("input directory");
        let input = root.path().join("sidecar.bin");
        fs::write(&input, b"input").expect("write sidecar");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Sidecar(input), calls.clone());
        assert_eq!(engine.allowed_input_roots(), None);
        let records = engine
            .generate(&recipe(), &options(&root.path().join("output")))
            .expect("unrestricted generation");
        assert_eq!(records.len(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn generation_option_defaults_match_cli_defaults() {
        let options = GenerateOptions::default();
        assert_eq!(options.output_dir, PathBuf::from("simforge-output"));
        assert_eq!(options.formats, vec![OutputFormat::Glb]);
        assert_eq!(options.seed, Seed(0));
        assert_eq!(options.count, 1);
        assert!(options.use_cache);
        assert_eq!(options.limits, GenerationLimits::default());

        let batch = BatchOptions::default();
        assert_eq!(batch.output_dir, PathBuf::from("simforge-output"));
        assert_eq!(batch.formats, vec![OutputFormat::Glb]);
        assert!(batch.use_cache);
        assert_eq!(batch.limits, GenerationLimits::default());
    }

    #[test]
    fn delivered_artifact_verification_accepts_directory_manifest_and_multifile_format() {
        let tmp = tempfile::tempdir().expect("create temporary directory in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format")
            .remove(0);
        fs::write(record.directory.join("asset.mtl"), b"materials")
            .expect("write test file in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format");
        let mut manifest = record.manifest.clone();
        let sidecar = Artifact::new(
            "asset.mtl",
            OutputFormat::Obj,
            9,
            blake3::hash(b"materials").to_hex().to_string(),
        );
        manifest.artifacts.push(sidecar);
        manifest
            .artifacts
            .sort_by(|left, right| left.path.cmp(&right.path));
        fs::write(
            record.directory.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("serialize manifest in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format"),
        )
        .expect("write manifest in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format");

        let report = crate::verify_artifacts(&record.directory, &verification_options())
            .expect("verify delivered artifacts in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format");
        assert_eq!(report.schema_version, 1);
        assert_eq!(
            report.directory,
            fs::canonicalize(&record.directory).expect("canonicalize generated directory in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format")
        );
        assert_eq!(report.total_bytes, 13);
        assert_eq!(report.manifest.artifacts.len(), 2);
        let from_file = crate::verify_artifacts(
            record.directory.join(MANIFEST_FILE),
            &verification_options(),
        )
        .expect("verify delivered artifacts in delivered_artifact_verification_accepts_directory_manifest_and_multifile_format");
        assert_eq!(from_file, report);
    }

    #[test]
    fn duplicate_artifact_paths_are_rejected_without_mutation() {
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in duplicate_artifact_paths_are_rejected_without_mutation",
        );
        let good_engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = good_engine
            .generate(&recipe(), &options(tmp.path()))
            .expect(
                "generate test artifacts in duplicate_artifact_paths_are_rejected_without_mutation",
            )
            .remove(0);
        let manifest_path = record.directory.join(MANIFEST_FILE);
        let mut manifest = record.manifest.clone();
        manifest.artifacts.push(manifest.artifacts[0].clone());
        let encoded = serde_json::to_vec(&manifest)
            .expect("serialize manifest in duplicate_artifact_paths_are_rejected_without_mutation");
        fs::write(&manifest_path, &encoded)
            .expect("write test file in duplicate_artifact_paths_are_rejected_without_mutation");
        let entries_before = fs::read_dir(&record.directory)
            .expect("read output directory entries in duplicate_artifact_paths_are_rejected_without_mutation")
            .count();

        assert!(matches!(
            crate::verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::read(&manifest_path).expect("read manifest or artifact bytes in duplicate_artifact_paths_are_rejected_without_mutation"),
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
                .expect("read output directory entries in duplicate_artifact_paths_are_rejected_without_mutation")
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
                .expect("read output directory entries in duplicate_artifact_paths_are_rejected_without_mutation")
                .count(),
            1
        );
    }

    #[test]
    fn delivered_verification_requires_explicit_format_coverage_and_respects_limits() {
        let tmp = tempfile::tempdir().expect("create temporary directory in delivered_verification_requires_explicit_format_coverage_and_respects_limits");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_verification_requires_explicit_format_coverage_and_respects_limits")
            .remove(0);
        let mut manifest = record.manifest.clone();
        manifest.generator.formats.push(OutputFormat::Stl);
        fs::write(
            record.directory.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("serialize manifest in delivered_verification_requires_explicit_format_coverage_and_respects_limits"),
        )
        .expect("write manifest in delivered_verification_requires_explicit_format_coverage_and_respects_limits");
        let mut options = verification_options();
        options.expected_formats = Some(vec![OutputFormat::Obj, OutputFormat::Stl]);
        assert!(matches!(
            crate::verify_artifacts(&record.directory, &options),
            Err(Error::Cache(_))
        ));
        options.expected_formats = Some(vec![OutputFormat::Obj, OutputFormat::Obj]);
        assert!(matches!(
            crate::verify_artifacts(&record.directory, &options),
            Err(Error::InvalidRecipe(_))
        ));
        options.expected_formats = None;
        options.limits.max_artifact_bytes = 3;
        assert!(matches!(
            crate::verify_artifacts(&record.directory, &options),
            Err(Error::Cache(_))
        ));
    }

    #[test]
    fn delivered_verification_rejects_corruption_and_does_not_modify_files() {
        let tmp = tempfile::tempdir().expect("create temporary directory in delivered_verification_rejects_corruption_and_does_not_modify_files");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_verification_rejects_corruption_and_does_not_modify_files")
            .remove(0);
        let manifest_before =
            fs::read(record.directory.join(MANIFEST_FILE)).expect("read manifest or artifact bytes in delivered_verification_rejects_corruption_and_does_not_modify_files");
        fs::write(record.directory.join("asset.obj"), b"changed").expect("write test file in delivered_verification_rejects_corruption_and_does_not_modify_files");
        let artifact_before =
            fs::read(record.directory.join("asset.obj")).expect("read manifest or artifact bytes in delivered_verification_rejects_corruption_and_does_not_modify_files");
        assert!(matches!(
            crate::verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::read(record.directory.join(MANIFEST_FILE)).expect("read manifest or artifact bytes in delivered_verification_rejects_corruption_and_does_not_modify_files"),
            manifest_before
        );
        assert_eq!(
            fs::read(record.directory.join("asset.obj")).expect("read manifest or artifact bytes in delivered_verification_rejects_corruption_and_does_not_modify_files"),
            artifact_before
        );
    }

    #[test]
    fn delivered_verification_rejects_inconsistent_geometry_metrics() {
        let tmp = tempfile::tempdir().expect("create temporary directory in delivered_verification_rejects_inconsistent_geometry_metrics");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_verification_rejects_inconsistent_geometry_metrics")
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
                serde_json::to_vec(&manifest).expect("serialize manifest in delivered_verification_rejects_inconsistent_geometry_metrics"),
            )
            .expect("write manifest in delivered_verification_rejects_inconsistent_geometry_metrics");
            assert!(matches!(
                crate::verify_artifacts(&record.directory, &verification_options()),
                Err(Error::Cache(_))
            ));
        }
    }

    #[test]
    fn delivered_verification_accepts_metrics_without_decoding_geometry() {
        let tmp = tempfile::tempdir().expect("create temporary directory in delivered_verification_accepts_metrics_without_decoding_geometry");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_verification_accepts_metrics_without_decoding_geometry")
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
            serde_json::to_vec(&manifest).expect("serialize manifest in delivered_verification_accepts_metrics_without_decoding_geometry"),
        )
        .expect("write manifest in delivered_verification_accepts_metrics_without_decoding_geometry");
        let report = crate::verify_artifacts(&record.directory, &verification_options())
            .expect("verify delivered artifacts in delivered_verification_accepts_metrics_without_decoding_geometry");
        assert_eq!(report.manifest.metrics, manifest.metrics);
    }

    #[cfg(unix)]
    #[test]
    fn delivered_verification_rejects_symlink_manifest() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in delivered_verification_rejects_symlink_manifest",
        );
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts in delivered_verification_rejects_symlink_manifest")
            .remove(0);
        let manifest = record.directory.join(MANIFEST_FILE);
        let backup = record.directory.join("manifest.backup");
        fs::rename(&manifest, &backup).expect(
            "move manifest to backup path in delivered_verification_rejects_symlink_manifest",
        );
        symlink(&backup, &manifest)
            .expect("create filesystem symlink in delivered_verification_rejects_symlink_manifest");
        assert!(matches!(
            crate::verify_artifacts(&record.directory, &verification_options()),
            Err(Error::Cache(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn delivered_verification_rejects_symlink_directory_with_trailing_separator() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().expect("create temporary directory");
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let record = engine
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate test artifacts")
            .remove(0);
        let link = tmp.path().join("link");
        symlink(&record.directory, &link).expect("create directory symlink");

        for supplied in [link.clone(), link.join(""), link.join(".")] {
            let result = crate::verify_artifacts(&supplied, &verification_options());
            assert!(
                matches!(&result, Err(Error::Cache(message)) if message.contains("is a symlink")),
                "{} was not rejected as a symlink: {result:?}",
                supplied.display()
            );
        }
    }

    #[test]
    fn delivered_verification_preserves_cancellation() {
        let tmp = tempfile::tempdir()
            .expect("create temporary directory in delivered_verification_preserves_cancellation");
        let token = CancellationToken::new();
        token.cancel();
        let before = fs::read_dir(tmp.path())
            .expect(
                "read output directory entries in delivered_verification_preserves_cancellation",
            )
            .count();
        assert!(matches!(
            crate::verify_artifacts_cancellable(tmp.path(), &verification_options(), &token),
            Err(Error::Cancelled)
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect(
                    "read output directory entries in delivered_verification_preserves_cancellation"
                )
                .count(),
            before
        );
    }

    #[test]
    fn cache_hit_revalidates_artifact_content_and_rejects_corruption() {
        let tmp = tempfile::tempdir().expect("create temporary directory in cache_hit_revalidates_artifact_content_and_rejects_corruption");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let options = options(tmp.path());
        let first = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in cache_hit_revalidates_artifact_content_and_rejects_corruption")
            .remove(0);
        assert!(!first.cache_hit);
        let hit = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in cache_hit_revalidates_artifact_content_and_rejects_corruption")
            .remove(0);
        assert!(hit.cache_hit);
        fs::write(hit.directory.join("asset.obj"), b"tampered").expect(
            "write test file in cache_hit_revalidates_artifact_content_and_rejects_corruption",
        );
        assert!(matches!(
            engine.generate(&recipe(), &options),
            Err(Error::Cache(_))
        ));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn oversized_sparse_cache_manifest_is_rejected_before_read() {
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in oversized_sparse_cache_manifest_is_rejected_before_read",
        );
        let engine = engine(Mode::Good, Arc::new(AtomicUsize::new(0)));
        let options = options(tmp.path());
        let record = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in oversized_sparse_cache_manifest_is_rejected_before_read")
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
            .expect("open manifest for truncation in oversized_sparse_cache_manifest_is_rejected_before_read");
        file.set_len(MAX_MANIFEST_BYTES as u64 + 1).expect(
            "set sparse manifest length in oversized_sparse_cache_manifest_is_rejected_before_read",
        );
        assert!(matches!(
            engine.generate(&recipe(), &options),
            Err(Error::Cache(_))
        ));
        assert_eq!(
            fs::metadata(manifest_path)
                .expect("read artifact metadata in oversized_sparse_cache_manifest_is_rejected_before_read")
                .len(),
            MAX_MANIFEST_BYTES as u64 + 1
        );
    }

    #[test]
    fn oversized_generated_manifest_is_bounded_and_staging_is_cleaned() {
        let tmp = tempfile::tempdir().expect("create temporary directory in oversized_generated_manifest_is_bounded_and_staging_is_cleaned");
        let engine = engine(Mode::OversizedMetadata, Arc::new(AtomicUsize::new(0)));
        assert!(matches!(
            engine.generate(&recipe(), &options(tmp.path())),
            Err(Error::Backend(_))
        ));
        assert_eq!(
            fs::read_dir(tmp.path())
                .expect("read output directory entries in oversized_generated_manifest_is_bounded_and_staging_is_cleaned")
                .count(),
            0
        );
    }

    #[test]
    fn generation_rejects_metrics_that_verification_would_reject() {
        let bounds = Some(simforge_core::Bounds {
            min: [0.0; 3],
            max: [1.0; 3],
        });
        let stats = |objects, vertices, triangles, bounds| GeometryStats {
            objects,
            vertices,
            triangles,
            bounds,
        };
        for metrics in [
            stats(1, 3, 1, None),
            stats(1, 0, 0, bounds),
            stats(0, 3, 0, bounds),
            stats(1, 0, 1, None),
        ] {
            let tmp = tempfile::tempdir().expect("create temporary directory");
            let engine = engine(Mode::Metrics(metrics), Arc::new(AtomicUsize::new(0)));
            let error = engine
                .generate(&recipe(), &options(tmp.path()))
                .expect_err("inconsistent generator metrics are rejected before publication");
            assert!(
                matches!(&error, Error::Backend(message) if message.contains("inconsistent")),
                "{metrics:?}: {error}"
            );
            assert_eq!(
                fs::read_dir(tmp.path()).expect("read output root").count(),
                0,
                "{metrics:?}: nothing is published"
            );
        }

        let tmp = tempfile::tempdir().expect("create temporary directory");
        let consistent = stats(1, 3, 1, bounds);
        let record = engine(Mode::Metrics(consistent), Arc::new(AtomicUsize::new(0)))
            .generate(&recipe(), &options(tmp.path()))
            .expect("consistent metrics publish")
            .remove(0);
        assert_eq!(
            record.manifest.metrics, consistent,
            "metrics are delivered as returned"
        );
        crate::verify_artifacts(&record.directory, &verification_options())
            .expect("what generation publishes, verification accepts");
    }

    #[test]
    fn cache_entry_must_match_every_identity_field_and_hold_a_regular_manifest() {
        let tmp = tempfile::tempdir().expect("create temporary directory");
        let record = engine(Mode::Good, Arc::new(AtomicUsize::new(0)))
            .generate(&recipe(), &options(tmp.path()))
            .expect("generate a cache entry")
            .remove(0);
        let manifest = &record.manifest;
        let limits = GenerationLimits::default();
        let token = CancellationToken::new();
        let mut other_generator = manifest.generator.clone();
        other_generator.version.push_str("-other");
        let expectation = |key, recipe_hash, generator, seed| CacheExpectation {
            key,
            recipe_hash,
            generator,
            seed,
            formats: &[OutputFormat::Obj],
            limits: &limits,
            cancellation: &token,
        };
        let rejection =
            |expected: &CacheExpectation<'_>| match verify_cache(&record.directory, expected) {
                Err(Error::Cache(message)) => message,
                other => panic!("expected a cache error, got {other:?}"),
            };
        let matching = expectation(
            &manifest.key,
            &manifest.recipe_hash,
            &manifest.generator,
            manifest.seed,
        );
        verify_cache(&record.directory, &matching).expect("the matching request is a cache hit");

        for mismatched in [
            expectation(
                "other-key",
                &manifest.recipe_hash,
                &manifest.generator,
                manifest.seed,
            ),
            expectation(
                &manifest.key,
                "other-hash",
                &manifest.generator,
                manifest.seed,
            ),
            expectation(
                &manifest.key,
                &manifest.recipe_hash,
                &other_generator,
                manifest.seed,
            ),
            expectation(
                &manifest.key,
                &manifest.recipe_hash,
                &manifest.generator,
                Seed(manifest.seed.0 + 1),
            ),
        ] {
            let message = rejection(&mismatched);
            assert!(message.contains("identity does not match"), "{message}");
        }

        let manifest_path = record.directory.join(MANIFEST_FILE);
        let mut newer = manifest.clone();
        newer.schema_version += 1;
        fs::write(
            &manifest_path,
            serde_json::to_vec(&newer).expect("serialize manifest"),
        )
        .expect("write manifest");
        let message = rejection(&matching);
        assert!(message.contains("identity does not match"), "{message}");

        fs::remove_file(&manifest_path).expect("remove manifest");
        fs::create_dir(&manifest_path).expect("put a directory at the manifest path");
        let message = rejection(&matching);
        assert!(message.contains("not a regular file"), "{message}");
    }

    #[test]
    fn manifest_reads_stop_at_exactly_the_size_cap() {
        let token = CancellationToken::new();
        let cap = MAX_MANIFEST_BYTES as u64;
        let exact = read_capped(&mut io::repeat(b' ').take(cap), 0, &token)
            .expect("a manifest of exactly the cap is read");
        assert_eq!(exact.len(), MAX_MANIFEST_BYTES, "every byte is kept");
        assert!(
            matches!(
                read_capped(&mut io::repeat(b' ').take(cap + 1), 0, &token),
                Err(Error::Cache(_))
            ),
            "a file that grew past the cap after it was opened is rejected"
        );

        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join(MANIFEST_FILE);
        fs::write(&path, vec![b' '; MAX_MANIFEST_BYTES]).expect("write manifest at the cap");
        assert_eq!(
            read_manifest(&path, &token)
                .expect("a file of exactly the cap is read")
                .len(),
            MAX_MANIFEST_BYTES,
            "the recorded length may equal the cap"
        );
        fs::write(&path, vec![b' '; MAX_MANIFEST_BYTES + 1]).expect("write manifest over the cap");
        assert!(
            matches!(read_manifest(&path, &token), Err(Error::Cache(_))),
            "a recorded length over the cap is rejected before reading"
        );
    }

    #[test]
    fn written_manifest_may_fill_the_size_cap_exactly() {
        let token = CancellationToken::new();
        let manifest_of = |padding: usize| {
            let descriptor = GeneratorDescriptor::new(
                "mock",
                "1",
                vec![OutputFormat::Obj],
                ExecutionModel::InProcess,
            );
            let mut manifest = AssetManifest::new(
                "key",
                "hash",
                descriptor,
                Seed(0),
                Vec::new(),
                GeometryStats::default(),
            );
            manifest.metadata.insert("pad".into(), "x".repeat(padding));
            manifest
        };
        // The file is the encoding plus one newline.
        let unpadded = serde_json::to_vec(&manifest_of(0))
            .expect("encode the unpadded manifest")
            .len()
            + 1;
        let fill = MAX_MANIFEST_BYTES - unpadded;

        let exact = tempfile::tempdir().expect("temporary directory for the exact manifest");
        write_manifest(exact.path(), &manifest_of(fill), &token)
            .expect("a manifest of exactly the cap is written");
        assert_eq!(
            fs::metadata(exact.path().join(MANIFEST_FILE))
                .expect("inspect the written manifest")
                .len(),
            MAX_MANIFEST_BYTES as u64,
            "the written file fills the cap"
        );
        let over = tempfile::tempdir().expect("temporary directory for the oversized manifest");
        assert!(
            matches!(
                write_manifest(over.path(), &manifest_of(fill + 1), &token),
                Err(Error::Backend(_))
            ),
            "one byte over the cap is rejected"
        );
    }

    #[test]
    fn produced_artifacts_must_be_nonempty_regular_files_at_confined_paths() {
        let token = CancellationToken::new();
        let tmp = tempfile::tempdir().expect("temporary directory");
        let staging = tmp.path().join("stage");
        fs::create_dir_all(staging.join("nested")).expect("create staging directories");
        fs::write(staging.join("empty.obj"), b"").expect("write an empty artifact");
        fs::write(tmp.path().join("outside.obj"), b"mesh").expect("write a file outside staging");

        let empty = [ProducedArtifact::new(
            PathBuf::from("empty.obj"),
            OutputFormat::Obj,
        )];
        let error = collect_artifacts(&staging, &empty, &[OutputFormat::Obj], 1024, &token)
            .expect_err("an empty artifact is rejected");
        assert!(
            matches!(&error, Error::Backend(message) if message.contains("empty artifact")),
            "{error}"
        );

        for unconfined in ["", "../outside.obj"] {
            let error = safe_artifact_path(&staging, Path::new(unconfined))
                .expect_err("an unconfined path is rejected");
            assert!(
                matches!(&error, Error::Backend(message) if message.contains("not a confined relative path")),
                "{unconfined:?}: {error}"
            );
        }
        let error = safe_artifact_path(&staging, Path::new("nested"))
            .expect_err("a directory is not an artifact");
        assert!(
            matches!(&error, Error::Backend(message) if message.contains("not a regular file")),
            "{error}"
        );
    }

    #[test]
    fn metrics_validation_draws_every_boundary() {
        let limits = GenerationLimits {
            max_objects: 2,
            max_vertices: 8,
            max_triangles: 4,
            ..GenerationLimits::default()
        };
        let bounds = |min, max| Some(simforge_core::Bounds { min, max });
        let unit = bounds([0.0; 3], [1.0; 3]);
        let stats = |objects, vertices, triangles, bounds| GeometryStats {
            objects,
            vertices,
            triangles,
            bounds,
        };
        for accepted in [
            GeometryStats::default(),
            stats(1, 0, 0, None),
            stats(1, 1, 0, bounds([0.5; 3], [0.5; 3])),
            stats(2, 8, 4, unit),
        ] {
            validate_metrics(accepted, &limits)
                .unwrap_or_else(|error| panic!("{accepted:?} is valid: {error}"));
        }
        for (rejected, reason) in [
            (stats(3, 8, 4, unit), "exceed"),
            (stats(2, 9, 4, unit), "exceed"),
            (stats(2, 8, 5, unit), "exceed"),
            (
                stats(1, 3, 1, bounds([f64::NAN, 0.0, 0.0], [1.0; 3])),
                "invalid",
            ),
            (
                stats(1, 3, 1, bounds([0.0; 3], [1.0, 1.0, f64::INFINITY])),
                "invalid",
            ),
            (stats(1, 3, 1, bounds([2.0, 0.0, 0.0], [1.0; 3])), "invalid"),
            (stats(1, 3, 1, bounds([0.0, 0.0, 2.0], [1.0; 3])), "invalid"),
            (stats(1, 3, 1, None), "inconsistent"),
            (stats(1, 0, 0, unit), "inconsistent"),
            (stats(0, 3, 0, unit), "inconsistent"),
            (stats(1, 0, 1, None), "inconsistent"),
        ] {
            let error = validate_metrics(rejected, &limits)
                .expect_err("metrics outside the contract are rejected");
            assert!(
                matches!(&error, Error::Backend(message) if message.contains(reason)),
                "{rejected:?}: {error}"
            );
        }
    }

    #[test]
    fn failed_generation_and_bad_artifact_paths_leave_no_cache_entry() {
        for mode in [
            Mode::ErrorAfterWrite,
            Mode::Traversal,
            Mode::Empty,
            Mode::OverLimitMetrics,
        ] {
            let tmp = tempfile::tempdir().expect("create temporary directory in failed_generation_and_bad_artifact_paths_leave_no_cache_entry");
            let calls = Arc::new(AtomicUsize::new(0));
            let engine = engine(mode, calls);
            assert!(engine.generate(&recipe(), &options(tmp.path())).is_err());
            let entries = fs::read_dir(tmp.path())
                .expect("read output directory entries in failed_generation_and_bad_artifact_paths_leave_no_cache_entry")
                .count();
            assert_eq!(entries, 0);
        }
    }

    #[test]
    fn registration_seed_range_byte_limit_and_cancellation_are_checked() {
        let tmp = tempfile::tempdir().expect("create temporary directory in registration_seed_range_byte_limit_and_cancellation_are_checked");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut duplicate = Engine::new();
        duplicate
            .register(Box::new(MockGenerator {
                calls: Arc::new(AtomicUsize::new(0)),
                mode: Mode::Good,
            }))
            .expect("register mock generator in registration_seed_range_byte_limit_and_cancellation_are_checked");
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
    fn cancelled_generation_does_not_create_output_root() {
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in cancelled_generation_does_not_create_output_root",
        );
        let output = tmp.path().join("not-created");
        let token = CancellationToken::new();
        token.cancel();
        let calls = Arc::new(AtomicUsize::new(0));
        assert!(matches!(
            engine(Mode::Good, calls.clone()).generate_cancellable(
                &recipe(),
                &options(&output),
                &token
            ),
            Err(Error::Cancelled)
        ));
        assert!(!output.exists());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn batch_preflight_checks_cancellation_between_jobs() {
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in batch_preflight_checks_cancellation_between_jobs",
        );
        let token = Arc::new(CancellationToken::new());
        let descriptor_calls = Arc::new(AtomicUsize::new(0));
        let mut engine = Engine::new();
        engine
            .register(Box::new(MockGenerator {
                calls: Arc::new(AtomicUsize::new(0)),
                mode: Mode::CancelPreflight {
                    token: token.clone(),
                    descriptor_calls: descriptor_calls.clone(),
                },
            }))
            .expect(
                "register cancelling generator in batch_preflight_checks_cancellation_between_jobs",
            );
        let batch = GenerationBatch::new(vec![
            GenerationJob::new(recipe(), Seed(1)),
            GenerationJob::new(recipe(), Seed(2)),
        ]);
        let options = BatchOptions {
            output_dir: tmp.path().join("not-created"),
            formats: vec![OutputFormat::Obj],
            use_cache: true,
            limits: GenerationLimits::default(),
        };

        assert!(matches!(
            engine.generate_batch_cancellable(&batch, &options, &token),
            Err(Error::Cancelled)
        ));
        assert_eq!(descriptor_calls.load(Ordering::SeqCst), 2);
        assert!(!options.output_dir.exists());
    }

    #[cfg(unix)]
    #[test]
    fn dangling_cache_symlink_is_a_cache_error_and_is_left_untouched() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in dangling_cache_symlink_is_a_cache_error_and_is_left_untouched",
        );
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let options = options(tmp.path());
        let record = engine
            .generate(&recipe(), &options)
            .expect("generate cache entry in dangling_cache_symlink_is_a_cache_error_and_is_left_untouched")
            .remove(0);
        fs::remove_dir_all(&record.directory).expect(
            "remove cache entry in dangling_cache_symlink_is_a_cache_error_and_is_left_untouched",
        );
        symlink("missing-cache-target", &record.directory)
            .expect("create dangling cache symlink in dangling_cache_symlink_is_a_cache_error_and_is_left_untouched");

        assert!(matches!(
            engine.generate(&recipe(), &options),
            Err(Error::Cache(_))
        ));
        assert!(fs::symlink_metadata(&record.directory)
            .expect("inspect dangling cache symlink in dangling_cache_symlink_is_a_cache_error_and_is_left_untouched")
            .file_type()
            .is_symlink());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn directory_sync_error_names_the_published_output() {
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in directory_sync_error_names_the_published_output",
        );
        let staging = tmp.path().join("staging");
        let published = tmp.path().join("published-output");
        fs::create_dir(&staging)
            .expect("create staging directory in directory_sync_error_names_the_published_output");
        fs::rename(&staging, &published)
            .expect("publish staging directory in directory_sync_error_names_the_published_output");
        let invalid_sync_root = tmp.path().join("not-a-directory");

        let error = sync_published_directory(&invalid_sync_root, &published)
            .expect_err("syncing a file path as a directory must fail");
        assert!(matches!(error, Error::Io(_)));
        assert!(error.to_string().contains(&published.display().to_string()));
        assert!(published.is_dir(), "published output must remain in place");
    }

    #[test]
    fn cancellation_during_input_discovery_prevents_generation_and_publication() {
        let tmp = tempfile::tempdir().expect("create temporary directory in cancellation_during_input_discovery_prevents_generation_and_publication");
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
                .expect("read output directory entries in cancellation_during_input_discovery_prevents_generation_and_publication")
                .count(),
            0
        );
    }

    #[test]
    fn no_cache_runs_publish_independent_results() {
        let tmp = tempfile::tempdir()
            .expect("create temporary directory in no_cache_runs_publish_independent_results");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut options = options(tmp.path());
        options.use_cache = false;
        let first = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in no_cache_runs_publish_independent_results")
            .remove(0);
        let second = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in no_cache_runs_publish_independent_results")
            .remove(0);
        assert!(
            !first.cache_hit && !second.cache_hit,
            "uncached generation records must both report cache misses"
        );
        assert_ne!(first.directory, second.directory);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn concurrent_cache_publication_converges_without_deleting_winner() {
        let tmp = tempfile::tempdir().expect("create temporary directory in concurrent_cache_publication_converges_without_deleting_winner");
        let barrier = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();
        for _ in 0..2 {
            let root = tmp.path().to_path_buf();
            let barrier = barrier.clone();
            workers.push(thread::spawn(move || {
                let calls = Arc::new(AtomicUsize::new(0));
                engine(Mode::Wait(barrier), calls)
                    .generate(&recipe(), &options(&root))
                    .expect("generate test artifacts in concurrent_cache_publication_converges_without_deleting_winner")
                    .remove(0)
            }));
        }
        let results: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().expect("join generation worker in concurrent_cache_publication_converges_without_deleting_winner"))
            .collect();
        assert_eq!(results[0].directory, results[1].directory);
        assert!(
            results.iter().any(|record| record.cache_hit),
            "concurrent generation should reuse the published cache entry"
        );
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
            verify_cache(&results[0].directory, &expectation).expect("verify cached generation in concurrent_cache_publication_converges_without_deleting_winner");
        assert_eq!(validated, results[0].manifest);
    }

    #[cfg(unix)]
    #[test]
    fn artifact_symlink_is_rejected() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir()
            .expect("create temporary directory in artifact_symlink_is_rejected");
        let staging = tmp.path().join("stage");
        let outside = tmp.path().join("outside");
        fs::create_dir(&staging).expect("create staging directory in artifact_symlink_is_rejected");
        fs::write(&outside, b"mesh").expect("write test file in artifact_symlink_is_rejected");
        symlink(&outside, staging.join("asset.obj"))
            .expect("create filesystem symlink in artifact_symlink_is_rejected");
        assert!(safe_artifact_path(&staging, Path::new("asset.obj")).is_err());
    }

    #[test]
    fn imported_resources_must_remain_unchanged_through_generation() {
        let tmp = tempfile::tempdir().expect("create temporary directory in imported_resources_must_remain_unchanged_through_generation");
        let source = tmp.path().join("source.bin");
        fs::write(&source, b"original").expect(
            "write test file in imported_resources_must_remain_unchanged_through_generation",
        );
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
                .expect("read output directory entries in imported_resources_must_remain_unchanged_through_generation")
                .count(),
            1
        );
    }

    #[test]
    fn non_regular_import_resources_are_rejected() {
        let tmp = tempfile::tempdir()
            .expect("create temporary directory in non_regular_import_resources_are_rejected");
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
        let tmp = tempfile::tempdir().expect(
            "create temporary directory in plugin_extensions_participate_in_cache_identity",
        );
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Good, calls.clone());
        let mut recipe = recipe();
        recipe
            .extensions
            .insert("mock:quality".into(), serde_json::json!({ "level": 1 }));
        let first = engine
            .generate(&recipe, &options(tmp.path()))
            .expect("generate test artifacts in plugin_extensions_participate_in_cache_identity")
            .remove(0);
        recipe
            .extensions
            .insert("mock:quality".into(), serde_json::json!({ "level": 2 }));
        let second = engine
            .generate(&recipe, &options(tmp.path()))
            .expect("generate test artifacts in plugin_extensions_participate_in_cache_identity")
            .remove(0);
        assert_ne!(first.manifest.key, second.manifest.key);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded() {
        let tmp = tempfile::tempdir().expect("create temporary directory in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded");
        let sidecar = tmp.path().join("dependency.bin");
        fs::write(&sidecar, b"first").expect("write test file in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded");
        let calls = Arc::new(AtomicUsize::new(0));
        let engine = engine(Mode::Sidecar(sidecar.clone()), calls.clone());
        let mut options = options(tmp.path());
        options.limits.max_input_bytes = 5;
        let first = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded")
            .remove(0);
        assert!(!first.cache_hit);
        fs::write(&sidecar, b"other").expect("write test file in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded");
        let second = engine
            .generate(&recipe(), &options)
            .expect("generate test artifacts in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded")
            .remove(0);
        assert_ne!(first.manifest.key, second.manifest.key);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        fs::write(&sidecar, b"too large").expect("write test file in declared_sidecar_changes_invalidate_cache_and_input_bytes_are_bounded");
        assert!(engine.generate(&recipe(), &options).is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
