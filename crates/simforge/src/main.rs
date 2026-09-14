use std::{
    error::Error,
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use clap::{Parser, Subcommand, ValueEnum};
use simforge::{
    AssetManifest, AssetRecipe, Engine, GenerateOptions, GenerationLimits, Generator,
    MAX_MANIFEST_BYTES, NativeGenerator, OutputFormat, Seed, VerifyOptions, analyze,
    verify_artifacts,
};

const MAX_RECIPE_BYTES: u64 = 1_048_576;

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
        #[arg(long, value_enum, action = clap::ArgAction::Append)]
        format: Vec<FormatArg>,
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
        #[arg(long, value_enum, action = clap::ArgAction::Append)]
        format: Vec<FormatArg>,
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

#[derive(Clone, Copy, Debug, ValueEnum)]
enum FormatArg {
    Obj,
    Stl,
    Ply,
    Glb,
    Gltf,
    Sdf,
    Blend,
    Abc,
    Fbx,
    Usd,
    Usda,
    Usdc,
    Usdz,
}

impl From<FormatArg> for OutputFormat {
    fn from(value: FormatArg) -> Self {
        match value {
            FormatArg::Obj => Self::Obj,
            FormatArg::Stl => Self::Stl,
            FormatArg::Ply => Self::Ply,
            FormatArg::Glb => Self::Glb,
            FormatArg::Gltf => Self::Gltf,
            FormatArg::Sdf => Self::Sdf,
            FormatArg::Blend => Self::Blend,
            FormatArg::Abc => Self::Abc,
            FormatArg::Fbx => Self::Fbx,
            FormatArg::Usd => Self::Usd,
            FormatArg::Usda => Self::Usda,
            FormatArg::Usdc => Self::Usdc,
            FormatArg::Usdz => Self::Usdz,
        }
    }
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
            let formats = if format.is_empty() {
                vec![OutputFormat::Glb]
            } else {
                format.into_iter().map(Into::into).collect()
            };
            let mut engine = Engine::new();
            match recipe.generator.as_str() {
                "native" => engine.register(Box::new(NativeGenerator::new()))?,
                "blender" => {
                    #[cfg(feature = "blender")]
                    engine.register(Box::new(
                        simforge::blender_worker::IsolatedBlenderGenerator::new()?,
                    ))?;
                    #[cfg(not(feature = "blender"))]
                    return Err(
                        "Blender support is disabled; rebuild with --features blender".into(),
                    );
                }
                _ => {}
            }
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
            let bytes = read_inspect_bounded(&path)?;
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
            let limits = GenerationLimits {
                max_artifact_bytes: max_bytes,
                ..GenerationLimits::default()
            };
            let options = VerifyOptions {
                limits,
                expected_formats: (!format.is_empty())
                    .then(|| format.into_iter().map(Into::into).collect()),
            };
            let report = verify_artifacts(path, &options)?;
            write_json(&serde_json::to_value(report)?)?;
        }
        Command::Analyze { recipe, seed } => {
            let recipe = read_recipe(&recipe)?;
            let analysis = analyze(&recipe, Seed(seed), &GenerationLimits::default())?;
            write_json(&serde_json::to_value(analysis)?)?;
        }
        Command::Generators => {
            let generators = vec![NativeGenerator::new().descriptor()];
            #[cfg(feature = "blender")]
            let generators = {
                let mut generators = generators;
                generators
                    .push(simforge::blender_worker::IsolatedBlenderGenerator::new()?.descriptor());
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

fn read_recipe(path: &Path) -> Result<AssetRecipe, Box<dyn Error>> {
    Ok(serde_json::from_slice(&read_bounded(path)?)?)
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    let file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open input {}: {error}", path.display()),
        )
    })?;
    if file.metadata()?.len() > MAX_RECIPE_BYTES {
        return Err(format!("input exceeds {MAX_RECIPE_BYTES} byte limit").into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_RECIPE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RECIPE_BYTES {
        return Err(format!("input exceeds {MAX_RECIPE_BYTES} byte limit").into());
    }
    Ok(bytes)
}

fn read_inspect_bounded(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    let limit = MAX_MANIFEST_BYTES as u64;
    let file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open input {}: {error}", path.display()),
        )
    })?;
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

fn write_json(value: &serde_json::Value) -> Result<(), Box<dyn Error>> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    serde_json::to_writer_pretty(&mut output, value)?;
    output.write_all(b"\n")?;
    Ok(())
}
