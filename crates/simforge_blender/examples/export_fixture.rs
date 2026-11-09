//! Exports the asymmetric fixture recipe in every Blender format into the given directory,
//! for the independent export reader.

use std::ffi::OsStr;
use std::path::PathBuf;
use std::{env, error, fs};

use simforge_blender::BlenderGenerator;
use simforge_core::{
    AssetRecipe, CancellationToken, GenerationLimits, GenerationRequest, Generator, OutputFormat,
    Seed,
};

const FIXTURE: &str = include_str!("../../simforge/tests/fixtures/asymmetric.json");
const FORMATS: &[OutputFormat] = &[
    OutputFormat::Glb,
    OutputFormat::Gltf,
    OutputFormat::Blend,
    OutputFormat::Obj,
    OutputFormat::Ply,
    OutputFormat::Stl,
    OutputFormat::Abc,
    OutputFormat::Fbx,
    OutputFormat::Usd,
    OutputFormat::Usda,
    OutputFormat::Usdc,
    OutputFormat::Usdz,
    OutputFormat::Sdf,
];

fn primary_extension(format: OutputFormat) -> Result<&'static str, String> {
    match format {
        OutputFormat::Glb => Ok("glb"),
        OutputFormat::Gltf => Ok("gltf"),
        OutputFormat::Blend => Ok("blend"),
        OutputFormat::Obj => Ok("obj"),
        OutputFormat::Ply => Ok("ply"),
        OutputFormat::Stl => Ok("stl"),
        OutputFormat::Abc => Ok("abc"),
        OutputFormat::Fbx => Ok("fbx"),
        OutputFormat::Usd => Ok("usd"),
        OutputFormat::Usda => Ok("usda"),
        OutputFormat::Usdc => Ok("usdc"),
        OutputFormat::Usdz => Ok("usdz"),
        OutputFormat::Sdf => Ok("sdf"),
        _ => Err(format!("unsupported Blender output format {format:?}")),
    }
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let output_dir = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: cargo run -p simforge_blender --example export_fixture -- <output-dir>")?;
    fs::create_dir_all(&output_dir)?;
    if fs::read_dir(&output_dir)?.next().is_some() {
        return Err(format!("output directory must be empty: {}", output_dir.display()).into());
    }

    let mut recipe: AssetRecipe = serde_json::from_str(FIXTURE)?;
    recipe.name = "model".into();
    recipe.generator = "blender".into();
    let generator = BlenderGenerator::try_new()?;
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let generated = generator.generate(&GenerationRequest::new(
        &recipe,
        &output_dir,
        FORMATS,
        Seed(31),
        &limits,
        &cancellation,
    ))?;

    for format in FORMATS {
        let extension = primary_extension(*format)?;
        let found = generated.artifacts.iter().any(|artifact| {
            artifact.format == *format && artifact.path.extension() == Some(OsStr::new(extension))
        });
        if !found {
            return Err(format!("Blender did not report a primary {format:?} artifact").into());
        }
    }

    let artifacts = generated
        .artifacts
        .iter()
        .map(|artifact| {
            let path = output_dir.join(&artifact.path);
            let bytes = fs::metadata(&path)?.len();
            if bytes == 0 {
                return Err(
                    format!("Blender produced an empty artifact: {}", path.display()).into(),
                );
            }
            let mut hasher = blake3::Hasher::new();
            hasher.update_reader(fs::File::open(&path)?)?;
            Ok(serde_json::json!({
                "path": artifact.path,
                "format": artifact.format,
                "bytes": bytes,
                "blake3": hasher.finalize().to_hex().to_string(),
            }))
        })
        .collect::<Result<Vec<_>, Box<dyn error::Error>>>()?;
    let manifest = serde_json::json!({
        "schema_version": 1,
        "recipe": recipe.name,
        "generator": generator.descriptor(),
        "seed": 31,
        "metrics": generated.metrics,
        "metadata": generated.metadata,
        "artifacts": artifacts,
    });
    fs::write(
        output_dir.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!("{}", output_dir.join("manifest.json").display());
    Ok(())
}
