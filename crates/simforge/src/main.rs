use std::collections::BTreeSet;
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand, ValueEnum};
#[cfg(feature = "blender")]
use simforge::blender_worker::IsolatedBlenderGenerator;
use simforge::{
    AssetManifest, AssetRecipe, BatchOptions, Engine, GenerateOptions, GenerationBatch,
    GenerationLimits, Generator, MAX_MANIFEST_BYTES, Mesh, NativeGenerator, OutputFormat, Seed,
    VerifyOptions,
};
use simforge_core::{MAX_BATCH_JSON_BYTES, MAX_RECIPE_JSON_BYTES};

const MAX_RECIPE_BYTES: u64 = MAX_RECIPE_JSON_BYTES as u64;
const MAX_BATCH_BYTES: u64 = MAX_BATCH_JSON_BYTES as u64;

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
        #[arg(long, default_value_t = 4_294_967_296)]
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
    },
    /// List generators and their advertised formats.
    Generators,
    /// Print a built-in recipe template as JSON.
    Example { name: ExampleName },
    /// Internal process-isolated Blender protocol entry point.
    #[command(name = "__worker", hide = true)]
    Worker {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        response: PathBuf,
    },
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

fn main() {
    if let Err(error) = run() {
        eprintln!("simforge: {error}");
        std::process::exit(2);
    }
}

// Keep command dispatch together so command order and output behavior stay visible.
#[allow(clippy::too_many_lines)]
fn run() -> Result<(), Box<dyn Error>> {
    match Cli::parse().command {
        Command::Generate {
            recipe,
            out,
            seed,
            count,
            format,
            no_cache,
        } => {
            let recipe = read_recipe(&recipe)?;
            let limits = GenerationLimits::default();
            if count > limits.max_variants {
                return Err(format!("count exceeds CLI limit of {}", limits.max_variants).into());
            }
            let formats = output_formats_or_glb(format);
            let mut engine = Engine::new();
            register_generator(&mut engine, &recipe.generator)?;
            let records = engine.generate(
                &recipe,
                &GenerateOptions {
                    output_dir: out,
                    formats,
                    seed: Seed(seed),
                    count,
                    use_cache: !no_cache,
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
        }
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
            let limits = GenerationLimits {
                max_artifact_bytes: max_bytes,
                ..GenerationLimits::default()
            };
            let options = VerifyOptions {
                limits,
                expected_formats: (!format.is_empty()).then_some(format),
            };
            let report = simforge::engine::verify_artifacts(path, &options)?;
            write_json(&serde_json::to_value(report)?)?;
        }
        Command::Analyze { recipe, seed } => {
            let recipe = read_recipe(&recipe)?;
            let analysis =
                simforge::native::analyze(&recipe, Seed(seed), &GenerationLimits::default())?;
            write_json(&serde_json::to_value(analysis)?)?;
        }
        Command::Quality { recipe, seed } => {
            let recipe = read_recipe(&recipe)?;
            let analysis = simforge::native::analyze_quality(
                &recipe,
                Seed(seed),
                &GenerationLimits::default(),
            )?;
            write_json(&serde_json::to_value(analysis)?)?;
        }
        Command::MeshQuality { mesh } => {
            let bytes = read_bounded(&mesh, MAX_RECIPE_BYTES)?;
            let mesh: Mesh = serde_json::from_slice(&bytes)?;
            let report = simforge::native::mesh_quality(&mesh, &GenerationLimits::default())?;
            write_json(&serde_json::to_value(report)?)?;
        }
        Command::Batch {
            batch,
            out,
            format,
            no_cache,
        } => {
            let bytes = read_bounded(&batch, MAX_BATCH_BYTES)?;
            let batch: GenerationBatch = serde_json::from_slice(&bytes)?;
            let limits = GenerationLimits::default();
            batch.validate(&limits)?;
            let formats = output_formats_or_glb(format);
            let mut engine = Engine::new();
            let generator_ids: BTreeSet<_> = batch
                .jobs
                .iter()
                .map(|job| job.recipe.generator.as_str())
                .collect();
            for generator_id in generator_ids {
                register_generator(&mut engine, generator_id)?;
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
            let generators = vec![NativeGenerator::new().descriptor()];
            #[cfg(feature = "blender")]
            let generators = {
                let mut generators = generators;
                generators.push(IsolatedBlenderGenerator::try_new()?.descriptor());
                generators
            };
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
        Command::Worker { request, response } => {
            #[cfg(feature = "blender")]
            simforge::blender_worker::run_worker(&request, &response)?;
            #[cfg(not(feature = "blender"))]
            {
                let _ = (request, response);
                return Err("Blender worker requires the blender feature".into());
            }
        }
    }
    Ok(())
}

fn register_generator(engine: &mut Engine, generator_id: &str) -> Result<(), Box<dyn Error>> {
    match generator_id {
        "native" => engine.register(Box::new(NativeGenerator::new()))?,
        "blender" => {
            #[cfg(feature = "blender")]
            engine.register(Box::new(IsolatedBlenderGenerator::try_new()?))?;
            #[cfg(not(feature = "blender"))]
            return Err("Blender support is disabled; rebuild with --features blender".into());
        }
        _ => {}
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
