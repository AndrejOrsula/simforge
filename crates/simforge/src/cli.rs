use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Args, Parser, Subcommand, ValueEnum};
use simforge_core::GeneratorDescriptor;

use crate::{
    AssetManifest, AssetRecipe, BatchOptions, Engine, GenerateOptions, GenerationBatch,
    GenerationLimits, Generator, MAX_MANIFEST_BYTES, Mesh, NativeGenerator, OutputFormat, Seed,
    VerifyOptions,
};
use simforge_core::{
    AssetCatalog, MAX_BATCH_JSON_BYTES, MAX_CATALOG_JSON_BYTES, MAX_RECIPE_JSON_BYTES,
};

const MAX_RECIPE_BYTES: u64 = MAX_RECIPE_JSON_BYTES as u64;
const MAX_BATCH_BYTES: u64 = MAX_BATCH_JSON_BYTES as u64;
/// `GenerationLimits::default().max_artifact_bytes`, the default of every artifact byte bound.
const DEFAULT_MAX_ARTIFACT_BYTES: u64 = 4_294_967_296;
/// The default `--worker-timeout`: 20 minutes per worker request.
pub const DEFAULT_WORKER_TIMEOUT: Duration = Duration::from_secs(DEFAULT_WORKER_TIMEOUT_SECONDS);
const DEFAULT_WORKER_TIMEOUT_SECONDS: u64 = 1200;

/// Generators a `simforge` build provides beyond the built-in native generator.
///
/// The portable CLI passes [`NativeOnly`]; an add-on build, such as the Blender backend's
/// `simforge` binary, passes its own implementation to [`run`] and keeps every other command.
pub trait Backends {
    /// Registers generator `id` with `engine` and returns `true`, or returns `false` when this
    /// build does not provide it. `worker_timeout` bounds each request of an isolated worker.
    ///
    /// # Errors
    ///
    /// Returns an error when the generator exists but cannot be constructed or registered.
    fn register(
        &self,
        engine: &mut Engine,
        id: &str,
        worker_timeout: Duration,
    ) -> Result<bool, Box<dyn Error>>;

    /// Descriptors of the generators this build adds, reported by `simforge generators`.
    ///
    /// # Errors
    ///
    /// Returns an error when a generator cannot be constructed to describe itself.
    fn descriptors(&self) -> Result<Vec<GeneratorDescriptor>, Box<dyn Error>>;

    /// Serves one worker session for the hidden `__worker` command.
    ///
    /// # Errors
    ///
    /// Returns an error when this build has no worker or the session fails.
    fn run_worker(&self, session: &Path) -> Result<(), Box<dyn Error>>;
}

/// The portable build: only the native generator.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeOnly;

impl Backends for NativeOnly {
    fn register(&self, _: &mut Engine, id: &str, _: Duration) -> Result<bool, Box<dyn Error>> {
        if id == "blender" {
            return Err("Blender support is not in this build; use the simforge binary built from crates/simforge_blender".into());
        }
        Ok(false)
    }

    fn descriptors(&self) -> Result<Vec<GeneratorDescriptor>, Box<dyn Error>> {
        Ok(Vec::new())
    }

    fn run_worker(&self, _: &Path) -> Result<(), Box<dyn Error>> {
        Err("the worker requires a build with an isolated generator backend".into())
    }
}

#[derive(Debug, Parser)]
#[command(name = "simforge", version, about = "Procedural asset generation")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Generate recipe variants into a directory.
    #[command(alias = "gen")]
    Generate {
        recipe: PathBuf,
        #[command(flatten)]
        generation: GenerationArgs,
    },
    /// Work with a bounded catalog of parameterized recipe templates.
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },
    /// Hash regular files with BLAKE3.
    Hash { files: Vec<PathBuf> },
    /// List, or with `--yes` remove, the engine-owned entries of an output root.
    Clean {
        out: PathBuf,
        /// Remove the listed entries instead of only listing them.
        #[arg(short, long)]
        yes: bool,
    },
    /// Parse and validate a recipe without generating files.
    Validate { recipe: PathBuf },
    /// Print a recipe or manifest as normalized JSON.
    Inspect { path: PathBuf },
    /// Verify delivered artifacts against their manifest.
    Verify {
        path: PathBuf,
        /// Require exactly these formats. Repeat to specify multiple formats.
        #[arg(long, value_parser = output_format_parser(), action = clap::ArgAction::Append)]
        format: Vec<OutputFormat>,
        /// Maximum aggregate artifact bytes.
        #[arg(long, default_value_t = DEFAULT_MAX_ARTIFACT_BYTES)]
        max_bytes: u64,
    },
    /// Analyze native recipe geometry without writing artifacts.
    Analyze {
        recipe: PathBuf,
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
    /// Analyze native recipe geometry and per-object mesh quality.
    Quality {
        recipe: PathBuf,
        #[arg(long, default_value_t = 0)]
        seed: u64,
    },
    /// Analyze topology and surface quality of a raw mesh JSON file.
    MeshQuality { mesh: PathBuf },
    /// Generate an ordered batch of explicit recipe/seed jobs.
    Batch {
        batch: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Output format. Repeat to request multiple formats.
        #[arg(long, value_parser = output_format_parser(), action = clap::ArgAction::Append)]
        format: Vec<OutputFormat>,
        #[arg(long)]
        no_cache: bool,
        /// Maximum aggregate artifact bytes; also bounds the Blender bake buffer estimate.
        #[arg(long, default_value_t = DEFAULT_MAX_ARTIFACT_BYTES)]
        max_artifact_bytes: u64,
        #[command(flatten)]
        worker: WorkerArgs,
    },
    /// List generators and their advertised formats.
    Generators,
    /// Print a built-in recipe template as JSON.
    Example { name: ExampleName },
    /// Internal process-isolated Blender protocol entry point.
    #[command(name = "__worker", hide = true)]
    Worker {
        #[arg(long)]
        session: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum CatalogCommand {
    /// List catalog assets in name order.
    List { catalog: PathBuf },
    /// Show one asset declaration.
    Show { catalog: PathBuf, asset: String },
    /// Instantiate a recipe from a catalog asset.
    Recipe {
        catalog: PathBuf,
        asset: String,
        #[arg(long = "set", value_name = "NAME=JSON", action = clap::ArgAction::Append)]
        set: Vec<String>,
        #[arg(long, value_name = "FILE")]
        params: Option<PathBuf>,
    },
    /// Instantiate and generate a catalog asset.
    Generate {
        catalog: PathBuf,
        asset: String,
        #[arg(long = "set", value_name = "NAME=JSON", action = clap::ArgAction::Append)]
        set: Vec<String>,
        #[arg(long, value_name = "FILE")]
        params: Option<PathBuf>,
        #[command(flatten)]
        generation: GenerationArgs,
    },
}

/// Options shared by `generate` and `catalog generate`.
#[derive(Debug, Args)]
struct GenerationArgs {
    #[arg(long, default_value = "simforge-output")]
    out: PathBuf,
    #[arg(long, default_value_t = 0)]
    seed: u64,
    #[arg(long, default_value_t = 1)]
    count: u32,
    /// Output format. Repeat to request multiple formats.
    #[arg(long, value_parser = output_format_parser(), action = clap::ArgAction::Append)]
    format: Vec<OutputFormat>,
    #[arg(long)]
    no_cache: bool,
    /// Maximum aggregate artifact bytes; also bounds the Blender bake buffer estimate.
    #[arg(long, default_value_t = DEFAULT_MAX_ARTIFACT_BYTES)]
    max_artifact_bytes: u64,
    #[command(flatten)]
    worker: WorkerArgs,
}

#[derive(Debug, Args)]
struct WorkerArgs {
    /// Deadline in seconds for each Blender worker request (startup, one dependency discovery
    /// or one variant); full-resolution texture bakes can need more than the default.
    #[arg(long, value_name = "SECONDS", default_value_t = DEFAULT_WORKER_TIMEOUT_SECONDS,
          value_parser = clap::value_parser!(u64).range(1..))]
    worker_timeout: u64,
}

impl WorkerArgs {
    fn timeout(&self) -> Duration {
        Duration::from_secs(self.worker_timeout)
    }
}

fn output_format_parser() -> impl TypedValueParser<Value = OutputFormat> {
    PossibleValuesParser::new(OutputFormat::ALL.iter().map(|format| format.as_str()))
        .try_map(|value: String| value.parse::<OutputFormat>())
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ExampleName {
    Cube,
    Terrain,
}

/// Runs the `simforge` command line with `backends`: JSON on stdout; on error, prints
/// `simforge: <error>` on stderr and exits with status 2.
pub fn main(backends: &dyn Backends) {
    if let Err(error) = run(backends) {
        eprintln!("simforge: {error}");
        std::process::exit(2);
    }
}

// Keep command dispatch together so command order and output behavior stay visible.
#[allow(clippy::too_many_lines)]
fn run(backends: &dyn Backends) -> Result<(), Box<dyn Error>> {
    match Cli::parse().command {
        Command::Generate { recipe, generation } => {
            let recipe = read_recipe(&recipe)?;
            generate_recipe(backends, &recipe, generation)?;
        }
        Command::Catalog { command } => match command {
            CatalogCommand::List { catalog } => {
                let (catalog, _) = read_catalog(&catalog)?;
                let assets = catalog
                    .assets
                    .iter()
                    .map(|(name, asset)| {
                        serde_json::json!({
                            "name": name,
                            "kind": asset.kind,
                            "description": asset.description,
                            "randomizable": asset.randomizable,
                            "tags": asset.tags,
                            "parameters": asset.parameters,
                        })
                    })
                    .collect::<Vec<_>>();
                write_json(&serde_json::Value::Array(assets))?;
            }
            CatalogCommand::Show { catalog, asset } => {
                let (catalog, _) = read_catalog(&catalog)?;
                let declaration = catalog
                    .assets
                    .get(&asset)
                    .ok_or_else(|| format!("catalog asset not found: {asset}"))?;
                let mut value = serde_json::to_value(declaration)?;
                value
                    .as_object_mut()
                    .expect("catalog asset is an object")
                    .insert("name".into(), serde_json::Value::String(asset));
                write_json(&value)?;
            }
            CatalogCommand::Recipe {
                catalog,
                asset,
                set,
                params,
            } => {
                let recipe = instantiate_catalog_recipe(&catalog, &asset, params.as_deref(), &set)?;
                write_json(&serde_json::to_value(recipe)?)?;
            }
            CatalogCommand::Generate {
                catalog,
                asset,
                set,
                params,
                generation,
            } => {
                let recipe = instantiate_catalog_recipe(&catalog, &asset, params.as_deref(), &set)?;
                generate_recipe(backends, &recipe, generation)?;
            }
        },
        Command::Hash { files } => {
            if files.is_empty() {
                return Err("hash requires at least one file".into());
            }
            let mut results = Vec::with_capacity(files.len());
            for path in files {
                results.push(hash_file(&path)?);
            }
            write_json(&serde_json::Value::Array(results))?;
        }
        Command::Clean { out, yes } => write_json(&clean_output_root(&out, yes)?)?,
        Command::Validate { recipe } => {
            let recipe = read_recipe(&recipe)?;
            recipe.validate(&GenerationLimits::default())?;
            write_json(&serde_json::json!({
                "valid": true,
                "schema_version": recipe.schema_version,
                "name": recipe.name,
                "generator": recipe.generator,
                "objects": recipe.objects.len(),
            }))?;
        }
        Command::Inspect { path } => {
            let path = if path.is_dir() {
                path.join("manifest.json")
            } else {
                path
            };
            let bytes = read_bounded(&path, MAX_MANIFEST_BYTES as u64)?;
            if bytes.len() as u64 > MAX_RECIPE_BYTES {
                let manifest: AssetManifest = serde_json::from_slice(&bytes).map_err(|_| {
                    format!(
                        "input exceeds recipe limit of {MAX_RECIPE_BYTES} bytes and is not a valid manifest"
                    )
                })?;
                write_json(&serde_json::json!({"type": "manifest", "manifest": manifest}))?;
            } else {
                let value: serde_json::Value = serde_json::from_slice(&bytes)?;
                if value.get("recipe_hash").is_some() && value.get("artifacts").is_some() {
                    let manifest: AssetManifest = serde_json::from_value(value)?;
                    write_json(&serde_json::json!({"type": "manifest", "manifest": manifest}))?;
                } else {
                    let recipe: AssetRecipe = serde_json::from_value(value)?;
                    write_json(&serde_json::json!({"type": "recipe", "recipe": recipe}))?;
                }
            }
        }
        Command::Verify {
            path,
            format,
            max_bytes,
        } => {
            if path.is_dir() {
                ensure_regular_input(&path.join("manifest.json"))?;
            } else {
                ensure_regular_input(&path)?;
            }
            let limits = artifact_limits(max_bytes);
            let options = VerifyOptions {
                limits,
                expected_formats: (!format.is_empty()).then_some(format),
            };
            let report = crate::engine::verify_artifacts(path, &options)?;
            write_json(&serde_json::to_value(report)?)?;
        }
        Command::Analyze { recipe, seed } => {
            let recipe = read_recipe(&recipe)?;
            let analysis =
                crate::native::analyze(&recipe, Seed(seed), &GenerationLimits::default())?;
            write_json(&serde_json::to_value(analysis)?)?;
        }
        Command::Quality { recipe, seed } => {
            let recipe = read_recipe(&recipe)?;
            let analysis =
                crate::native::analyze_quality(&recipe, Seed(seed), &GenerationLimits::default())?;
            write_json(&serde_json::to_value(analysis)?)?;
        }
        Command::MeshQuality { mesh } => {
            let bytes = read_bounded(&mesh, MAX_RECIPE_BYTES)?;
            let mesh: Mesh = serde_json::from_slice(&bytes)?;
            let report = crate::native::mesh_quality(&mesh, &GenerationLimits::default())?;
            write_json(&serde_json::to_value(report)?)?;
        }
        Command::Batch {
            batch,
            out,
            format,
            no_cache,
            max_artifact_bytes,
            worker,
        } => {
            let bytes = read_bounded(&batch, MAX_BATCH_BYTES)?;
            let batch: GenerationBatch = serde_json::from_slice(&bytes)?;
            let limits = artifact_limits(max_artifact_bytes);
            batch.validate(&limits)?;
            let formats = output_formats_or_glb(format);
            let mut engine = Engine::new();
            let generator_ids: BTreeSet<_> = batch
                .jobs
                .iter()
                .map(|job| job.recipe.generator.as_str())
                .collect();
            for generator_id in generator_ids {
                register_generator(backends, &mut engine, generator_id, worker.timeout())?;
            }
            let results = engine.generate_batch(
                &batch,
                &BatchOptions {
                    output_dir: out,
                    formats,
                    use_cache: !no_cache,
                    limits,
                },
            )?;
            write_json(&serde_json::to_value(results)?)?;
        }
        Command::Generators => {
            let mut generators = vec![NativeGenerator::new().descriptor()];
            generators.extend(backends.descriptors()?);
            write_json(&serde_json::to_value(generators)?)?;
        }
        Command::Example { name } => {
            let template = match name {
                ExampleName::Cube => include_str!("../examples/cube.json"),
                ExampleName::Terrain => include_str!("../examples/terrain.json"),
            };
            let value: serde_json::Value = serde_json::from_str(template)?;
            write_json(&value)?;
        }
        Command::Worker { session } => backends.run_worker(&session)?,
    }
    Ok(())
}

/// Default generation limits with a caller-selected aggregate artifact byte bound.
fn artifact_limits(max_artifact_bytes: u64) -> GenerationLimits {
    GenerationLimits {
        max_artifact_bytes,
        ..GenerationLimits::default()
    }
}

fn generate_recipe(
    backends: &dyn Backends,
    recipe: &AssetRecipe,
    args: GenerationArgs,
) -> Result<(), Box<dyn Error>> {
    let limits = artifact_limits(args.max_artifact_bytes);
    if args.count > limits.max_variants {
        return Err(format!("count exceeds CLI limit of {}", limits.max_variants).into());
    }
    let formats = output_formats_or_glb(args.format);
    let mut engine = Engine::new();
    register_generator(
        backends,
        &mut engine,
        &recipe.generator,
        args.worker.timeout(),
    )?;
    let records = engine.generate(
        recipe,
        &GenerateOptions {
            output_dir: args.out,
            formats,
            seed: Seed(args.seed),
            count: args.count,
            use_cache: !args.no_cache,
            limits,
        },
    )?;
    let output: Vec<_> = records
        .into_iter()
        .map(|record| {
            serde_json::json!({
                "directory": record.directory,
                "manifest": record.manifest,
                "cache_hit": record.cache_hit,
            })
        })
        .collect();
    write_json(&serde_json::Value::Array(output))?;
    Ok(())
}

fn register_generator(
    backends: &dyn Backends,
    engine: &mut Engine,
    generator_id: &str,
    worker_timeout: Duration,
) -> Result<(), Box<dyn Error>> {
    if generator_id == "native" {
        engine.register(Box::new(NativeGenerator::new()))?;
    } else {
        // An unknown generator is left unregistered; the engine reports it.
        backends.register(engine, generator_id, worker_timeout)?;
    }
    Ok(())
}

fn output_formats_or_glb(formats: Vec<OutputFormat>) -> Vec<OutputFormat> {
    if formats.is_empty() {
        vec![OutputFormat::Glb]
    } else {
        formats
    }
}

fn read_recipe(path: &Path) -> Result<AssetRecipe, Box<dyn Error>> {
    Ok(serde_json::from_slice(&read_bounded(
        path,
        MAX_RECIPE_BYTES,
    )?)?)
}

fn read_catalog(path: &Path) -> Result<(AssetCatalog, PathBuf), Box<dyn Error>> {
    let bytes = read_bounded(path, MAX_CATALOG_JSON_BYTES as u64)?;
    let catalog = AssetCatalog::from_json_slice(&bytes)?;
    let canonical = path.canonicalize()?;
    let parent = canonical
        .parent()
        .ok_or_else(|| format!("catalog path has no parent directory: {}", path.display()))?;
    Ok((catalog, parent.to_path_buf()))
}

fn instantiate_catalog_recipe(
    catalog_path: &Path,
    asset_name: &str,
    params_path: Option<&Path>,
    sets: &[String],
) -> Result<AssetRecipe, Box<dyn Error>> {
    let (catalog, base_dir) = read_catalog(catalog_path)?;
    let mut params = if let Some(path) = params_path {
        let bytes = read_bounded(path, MAX_RECIPE_BYTES)?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)?;
        serde_json::from_value::<BTreeMap<String, serde_json::Value>>(value)?
    } else {
        BTreeMap::new()
    };
    let mut seen = BTreeSet::new();
    for entry in sets {
        let (name, raw_value) = entry
            .split_once('=')
            .ok_or_else(|| format!("invalid --set value {entry:?}; expected NAME=JSON"))?;
        if name.is_empty() {
            return Err("--set parameter name cannot be empty".into());
        }
        if !seen.insert(name) {
            return Err(format!("parameter set more than once: {name}").into());
        }
        let value: serde_json::Value = serde_json::from_str(raw_value)
            .map_err(|error| format!("invalid JSON for parameter {name}: {error}"))?;
        params.insert(name.to_owned(), value);
    }
    Ok(catalog.instantiate(asset_name, &params, &base_dir)?)
}

fn hash_file(path: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    use std::io::Read;

    ensure_regular_path(path)?;
    let mut file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open input {}: {error}", path.display()),
        )
    })?;
    ensure_regular_handle(&file, path)?;
    let mut hasher = blake3::Hasher::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        bytes = bytes
            .checked_add(read as u64)
            .ok_or("file byte count exceeds u64")?;
        hasher.update(&buffer[..read]);
    }
    Ok(serde_json::json!({
        "path": path.display().to_string(),
        "bytes": bytes,
        "blake3": hasher.finalize().to_hex().to_string(),
    }))
}

/// Lists, and with `remove` deletes, the engine-owned entries of an output root: `<key>` and
/// `<key>-.simforge-stage-*` publications holding a regular `manifest.json`, and leftover
/// `.simforge-stage-*` staging directories. Symlinks and every other entry are left alone.
///
/// The root is resolved once and made the working directory; every later lookup and removal
/// uses a single-component name relative to it, so replacing the root path afterwards (for
/// example with a symlink) cannot redirect a removal. This changes the process working
/// directory, which the CLI no longer needs once cleaning starts.
fn clean_output_root(root: &Path, remove: bool) -> Result<serde_json::Value, Box<dyn Error>> {
    let mut owned = Vec::new();
    match fs::metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
        Ok(metadata) if !metadata.is_dir() => {
            return Err(format!("output root is not a directory: {}", root.display()).into());
        }
        Ok(_) => {
            std::env::set_current_dir(root)?;
            for entry in fs::read_dir(".")? {
                let entry = entry?;
                let name = PathBuf::from(entry.file_name());
                if entry.file_type()?.is_dir() && is_engine_owned(&name) {
                    owned.push(name);
                }
            }
        }
    }
    owned.sort();
    let mut entries = Vec::with_capacity(owned.len());
    let mut total = 0_u64;
    for name in owned {
        let path = root.join(&name);
        let bytes = tree_bytes(&name)?;
        total = total.saturating_add(bytes);
        if remove {
            fs::remove_dir_all(&name).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("failed to remove {}: {error}", path.display()),
                )
            })?;
        }
        entries.push(serde_json::json!({"path": path.display().to_string(), "bytes": bytes}));
    }
    Ok(serde_json::json!({
        "root": root.display().to_string(),
        "removed": remove,
        "entries": entries,
        "bytes": total,
    }))
}

fn is_engine_owned(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    if name.starts_with(".simforge-stage-") {
        return true;
    }
    let Some((key, suffix)) = name.split_at_checked(64) else {
        return false;
    };
    key.bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        && (suffix.is_empty() || suffix.starts_with("-.simforge-stage-"))
        && fs::symlink_metadata(path.join("manifest.json")).is_ok_and(|metadata| metadata.is_file())
}

/// Bytes of the regular files below `root`, without following symlinks.
fn tree_bytes(root: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                total = total.saturating_add(entry.metadata()?.len());
            }
        }
    }
    Ok(total)
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, Box<dyn Error>> {
    use std::io::Read;

    ensure_regular_path(path)?;
    let file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open input {}: {error}", path.display()),
        )
    })?;
    ensure_regular_handle(&file, path)?;
    if file.metadata()?.len() > limit {
        return Err(format!("input exceeds {limit} byte limit").into());
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(format!("input exceeds {limit} byte limit").into());
    }
    Ok(bytes)
}

fn ensure_regular_input(path: &Path) -> Result<(), Box<dyn Error>> {
    ensure_regular_path(path)?;
    let file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open input {}: {error}", path.display()),
        )
    })?;
    ensure_regular_handle(&file, path)
}

fn ensure_regular_path(path: &Path) -> Result<(), Box<dyn Error>> {
    let metadata = fs::metadata(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to inspect input {}: {error}", path.display()),
        )
    })?;
    if !metadata.is_file() {
        return Err(format!("input {} is not a regular file", path.display()).into());
    }
    Ok(())
}

fn ensure_regular_handle(file: &File, path: &Path) -> Result<(), Box<dyn Error>> {
    if !file.metadata()?.is_file() {
        return Err(format!("input {} is not a regular file", path.display()).into());
    }
    Ok(())
}

fn write_json(value: &serde_json::Value) -> Result<(), Box<dyn Error>> {
    use std::io::Write;

    let stdout = io::stdout();
    let mut output = stdout.lock();
    serde_json::to_writer_pretty(&mut output, value)?;
    output.write_all(b"\n")?;
    Ok(())
}
