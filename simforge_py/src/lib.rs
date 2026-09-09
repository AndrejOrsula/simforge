use std::path::PathBuf;

use pyo3::{
    create_exception,
    exceptions::{PyIOError, PyValueError},
    prelude::*,
    types::{PyModule, PyString},
};
use simforge_core::{AssetRecipe, Error, GenerationLimits, Generator, OutputFormat, Seed};
use simforge_engine::{Engine, GenerateOptions};
use simforge_native::NativeGenerator;

create_exception!(_simforge, SimForgeError, pyo3::exceptions::PyException);
create_exception!(_simforge, InvalidRecipeError, SimForgeError);
create_exception!(_simforge, UnsupportedError, SimForgeError);
create_exception!(_simforge, BackendError, SimForgeError);
create_exception!(_simforge, CacheError, SimForgeError);
create_exception!(_simforge, CancelledError, SimForgeError);

const MAX_JSON_INPUT_BYTES: usize = 1024 * 1024;

fn error_to_python(error: Error) -> PyErr {
    let message = error.to_string();
    match error {
        Error::InvalidRecipe(_) | Error::Graph(_) | Error::Json(_) => {
            InvalidRecipeError::new_err(message)
        }
        Error::Unsupported(_) => UnsupportedError::new_err(message),
        Error::Backend(_) => BackendError::new_err(message),
        Error::Cache(_) => CacheError::new_err(message),
        Error::Cancelled => CancelledError::new_err(message),
        Error::Io(_) => PyIOError::new_err(message),
    }
}

fn recipe_json(recipe: &Bound<'_, PyAny>) -> PyResult<String> {
    if let Ok(json_string) = recipe.cast::<PyString>() {
        let json = json_string.to_str()?;
        if json.len() > MAX_JSON_INPUT_BYTES {
            return Err(PyValueError::new_err(format!(
                "JSON input exceeds {MAX_JSON_INPUT_BYTES} byte limit"
            )));
        }
        return Ok(json.to_owned());
    }

    let json = recipe.py().import("json")?;
    let encoder = json.getattr("JSONEncoder")?.call0()?;
    let chunks = encoder.call_method1("iterencode", (recipe,))?;
    let mut output = String::new();
    for chunk in chunks.try_iter()? {
        let chunk = chunk?;
        let chunk = chunk.cast::<PyString>()?.to_str()?;
        let size = output.len().checked_add(chunk.len()).ok_or_else(|| {
            PyValueError::new_err(format!(
                "JSON input exceeds {MAX_JSON_INPUT_BYTES} byte limit"
            ))
        })?;
        if size > MAX_JSON_INPUT_BYTES {
            return Err(PyValueError::new_err(format!(
                "JSON input exceeds {MAX_JSON_INPUT_BYTES} byte limit"
            )));
        }
        output.push_str(chunk);
    }
    Ok(output)
}

fn parse_recipe(recipe: &Bound<'_, PyAny>) -> PyResult<AssetRecipe> {
    let json = recipe_json(recipe)?;
    serde_json::from_str(&json).map_err(|error| InvalidRecipeError::new_err(error.to_string()))
}

fn json_value<'py>(py: Python<'py>, value: &impl serde::Serialize) -> PyResult<Bound<'py, PyAny>> {
    let json =
        serde_json::to_string(value).map_err(|error| PyValueError::new_err(error.to_string()))?;
    py.import("json")?.call_method1("loads", (json,))
}

fn output_format(name: &str) -> PyResult<OutputFormat> {
    let format = match name {
        "obj" => OutputFormat::Obj,
        "stl" => OutputFormat::Stl,
        "ply" => OutputFormat::Ply,
        "glb" => OutputFormat::Glb,
        "gltf" => OutputFormat::Gltf,
        "sdf" => OutputFormat::Sdf,
        "blend" => OutputFormat::Blend,
        "abc" => OutputFormat::Abc,
        "fbx" => OutputFormat::Fbx,
        "usd" => OutputFormat::Usd,
        "usda" => OutputFormat::Usda,
        "usdc" => OutputFormat::Usdc,
        "usdz" => OutputFormat::Usdz,
        _ => {
            return Err(UnsupportedError::new_err(format!(
                "unknown output format {name:?}"
            )));
        }
    };
    Ok(format)
}

/// Validate a versioned recipe supplied as JSON text or a JSON-compatible mapping.
#[pyfunction]
#[pyo3(signature = (recipe))]
fn validate_recipe(py: Python<'_>, recipe: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let limits = GenerationLimits::default();
    recipe.validate(&limits).map_err(error_to_python)?;
    let result = serde_json::json!({
        "valid": true,
        "schema_version": recipe.schema_version,
        "name": recipe.name,
        "generator": recipe.generator,
        "objects": recipe.objects.len(),
        "recipe_hash": recipe.canonical_hash().map_err(error_to_python)?,
    });
    Ok(json_value(py, &result)?.unbind())
}

/// Return capabilities registered by the portable Python package.
#[pyfunction]
fn capabilities(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let generator = NativeGenerator::new();
    let descriptor = generator.descriptor();
    Ok(json_value(
        py,
        &serde_json::json!({
            "generators": [descriptor],
            "backends": ["native"],
        }),
    )?
    .unbind())
}

/// Evaluate a portable geometry graph and return the shared mesh JSON contract.
#[pyfunction]
#[pyo3(signature = (graph, seed=0))]
fn evaluate_graph(py: Python<'_>, graph: &Bound<'_, PyAny>, seed: u64) -> PyResult<Py<PyAny>> {
    let json = recipe_json(graph)?;
    let graph: simforge_core::simforge_graph::Graph = serde_json::from_str(&json)
        .map_err(|error| InvalidRecipeError::new_err(error.to_string()))?;
    let limits = GenerationLimits::default();
    let mesh = py
        .detach(move || simforge_native::evaluate_graph(&graph, Seed(seed), &limits))
        .map_err(error_to_python)?;
    Ok(json_value(py, &mesh)?.unbind())
}

/// Generate a batch of native assets and return their verified manifests.
#[pyfunction]
#[pyo3(signature = (recipe, output_dir, formats=None, seed=0, count=1, use_cache=true))]
fn generate(
    py: Python<'_>,
    recipe: &Bound<'_, PyAny>,
    output_dir: PathBuf,
    formats: Option<Vec<String>>,
    seed: u64,
    count: u32,
    use_cache: bool,
) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let formats = formats
        .unwrap_or_else(|| vec!["obj".to_owned()])
        .iter()
        .map(|format| output_format(format))
        .collect::<PyResult<Vec<_>>>()?;
    let records = py
        .detach(move || {
            let mut engine = Engine::new();
            engine.register(Box::new(NativeGenerator::new()))?;
            engine.generate(
                &recipe,
                &GenerateOptions {
                    output_dir,
                    formats,
                    seed: Seed(seed),
                    count,
                    use_cache,
                    limits: GenerationLimits::default(),
                },
            )
        })
        .map_err(error_to_python)?;
    let records = records
        .into_iter()
        .map(|record| {
            serde_json::json!({
                "directory": record.directory,
                "manifest": record.manifest,
                "cache_hit": record.cache_hit,
            })
        })
        .collect::<Vec<_>>();
    Ok(json_value(py, &records)?.unbind())
}

#[pymodule]
fn _simforge(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("SimForgeError", module.py().get_type::<SimForgeError>())?;
    module.add(
        "InvalidRecipeError",
        module.py().get_type::<InvalidRecipeError>(),
    )?;
    module.add(
        "UnsupportedError",
        module.py().get_type::<UnsupportedError>(),
    )?;
    module.add("BackendError", module.py().get_type::<BackendError>())?;
    module.add("CacheError", module.py().get_type::<CacheError>())?;
    module.add("CancelledError", module.py().get_type::<CancelledError>())?;
    module.add_function(wrap_pyfunction!(validate_recipe, module)?)?;
    module.add_function(wrap_pyfunction!(generate, module)?)?;
    module.add_function(wrap_pyfunction!(capabilities, module)?)?;
    module.add_function(wrap_pyfunction!(evaluate_graph, module)?)?;
    Ok(())
}
