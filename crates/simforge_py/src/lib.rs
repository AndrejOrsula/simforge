//! Native-only Python extension `simforge._simforge`: validation, evaluation, generation,
//! verification, analysis and catalogs over JSON contracts, with cooperative cancellation.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use pyo3::exceptions::{PyException, PyIOError, PyValueError};
use pyo3::prelude::{Bound, Py, PyAny, PyErr, PyRef, PyResult, Python};
use pyo3::types::{
    PyAnyMethods, PyDict, PyDictMethods, PyList, PyModule, PyString, PyStringMethods,
};
use pyo3::{create_exception, pyclass, pyfunction, pymethods, pymodule, wrap_pyfunction};
use serde::Serialize;
use serde::de::DeserializeOwned;
use simforge_core::{
    AssetCatalog, AssetRecipe, CancellationToken, Error, GenerationLimits, Generator,
    MAX_BATCH_JSON_BYTES, MAX_CATALOG_JSON_BYTES, MAX_RECIPE_JSON_BYTES, Mesh, OutputFormat, Seed,
};
use simforge_engine::{BatchOptions, Engine, GenerateOptions, GenerationBatch, VerifyOptions};
use simforge_native::NativeGenerator;

create_exception!(
    _simforge,
    SimForgeError,
    PyException,
    "Base class of every SimForge error."
);
create_exception!(
    _simforge,
    InvalidRecipeError,
    SimForgeError,
    "A recipe, graph or JSON input failed validation."
);
create_exception!(
    _simforge,
    UnsupportedError,
    SimForgeError,
    "The request needs a generator, format or feature this build does not support."
);
create_exception!(
    _simforge,
    BackendError,
    SimForgeError,
    "The generator backend failed, or the error has no more specific class."
);
create_exception!(
    _simforge,
    CacheError,
    SimForgeError,
    "A cache entry or delivered artifact failed its integrity checks."
);
create_exception!(
    _simforge,
    CancelledError,
    SimForgeError,
    "Work observed its cancellation token."
);

const MAX_JSON_INPUT_BYTES: usize = MAX_RECIPE_JSON_BYTES;
const MAX_BATCH_JSON_INPUT_BYTES: usize = MAX_BATCH_JSON_BYTES;

#[pyclass(name = "CancellationToken", module = "simforge._simforge")]
#[derive(Clone, Debug)]
struct PyCancellationToken {
    inner: CancellationToken,
}

#[pymethods]
impl PyCancellationToken {
    #[new]
    fn new() -> Self {
        Self {
            inner: CancellationToken::new(),
        }
    }

    fn cancel(&self) {
        self.inner.cancel();
    }

    fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

fn error_to_python(error: &Error) -> PyErr {
    let message = error.to_string();
    match error {
        Error::InvalidRecipe(_) | Error::Graph(_) | Error::Json(_) => {
            InvalidRecipeError::new_err(message)
        }
        Error::Unsupported(_) => UnsupportedError::new_err(message),
        Error::Cache(_) => CacheError::new_err(message),
        Error::Cancelled => CancelledError::new_err(message),
        Error::Io(_) => PyIOError::new_err(message),
        // Backend and future unclassified core errors use the backend exception.
        _ => BackendError::new_err(message),
    }
}

fn recipe_json(recipe: &Bound<'_, PyAny>) -> PyResult<String> {
    bounded_json(recipe, MAX_JSON_INPUT_BYTES)
}

fn bounded_json(value: &Bound<'_, PyAny>, max_bytes: usize) -> PyResult<String> {
    if let Ok(json_string) = value.cast::<PyString>() {
        let json = json_string.to_str()?;
        if json.len() > max_bytes {
            return Err(PyValueError::new_err(format!(
                "JSON input exceeds {max_bytes} byte limit"
            )));
        }
        return Ok(json.to_owned());
    }

    // Encode without `\uXXXX` escapes, so the cap counts the UTF-8 bytes a string input of
    // the same document would have.
    let json = value.py().import("json")?;
    let options = PyDict::new(value.py());
    options.set_item("ensure_ascii", false)?;
    let encoder = json.getattr("JSONEncoder")?.call((), Some(&options))?;
    let chunks = encoder.call_method1("iterencode", (value,))?;
    let mut output = String::new();
    for chunk in chunks.try_iter()? {
        let chunk = chunk?;
        let chunk = chunk.cast::<PyString>()?.to_str()?;
        let size = output.len().checked_add(chunk.len()).ok_or_else(|| {
            PyValueError::new_err(format!("JSON input exceeds {max_bytes} byte limit"))
        })?;
        if size > max_bytes {
            return Err(PyValueError::new_err(format!(
                "JSON input exceeds {max_bytes} byte limit"
            )));
        }
        output.push_str(chunk);
    }
    Ok(output)
}

fn parse_json<T: DeserializeOwned>(json: &str) -> PyResult<T> {
    serde_json::from_str(json).map_err(|error| InvalidRecipeError::new_err(error.to_string()))
}

fn parse_recipe(recipe: &Bound<'_, PyAny>) -> PyResult<AssetRecipe> {
    parse_json(&recipe_json(recipe)?)
}

fn parse_value<T: DeserializeOwned>(value: &Bound<'_, PyAny>, max_bytes: usize) -> PyResult<T> {
    parse_json(&bounded_json(value, max_bytes)?)
}

fn cancellation_token(token: Option<PyRef<'_, PyCancellationToken>>) -> CancellationToken {
    token.map_or_else(CancellationToken::new, |token| token.inner.clone())
}

fn path_buf(py: Python<'_>, path: &Bound<'_, PyAny>) -> PyResult<PathBuf> {
    let value = py
        .import("os")?
        .getattr("fspath")?
        .call1((path,))
        .map_err(|_| InvalidRecipeError::new_err("path must be a string or os.PathLike"))?;
    let value = value
        .cast::<PyString>()
        .map_err(|_| InvalidRecipeError::new_err("path must resolve to a string"))?
        .to_str()?;
    Ok(PathBuf::from(value))
}

/// Read and validate a catalog without touching Python objects, so callers can detach.
fn read_catalog(path: &Path) -> PyResult<(AssetCatalog, PathBuf)> {
    let canonical =
        fs::canonicalize(path).map_err(|error| PyIOError::new_err(error.to_string()))?;
    let parent = canonical
        .parent()
        .ok_or_else(|| PyValueError::new_err("catalog path has no parent directory"))?
        .to_path_buf();
    let path_metadata =
        fs::metadata(&canonical).map_err(|error| PyIOError::new_err(error.to_string()))?;
    if !path_metadata.is_file() {
        return Err(PyValueError::new_err("catalog path must be a regular file"));
    }
    if path_metadata.len() > MAX_CATALOG_JSON_BYTES as u64 {
        return Err(PyValueError::new_err(format!(
            "catalog JSON exceeds {MAX_CATALOG_JSON_BYTES} bytes"
        )));
    }
    let file = File::open(&canonical).map_err(|error| PyIOError::new_err(error.to_string()))?;
    let metadata = file
        .metadata()
        .map_err(|error| PyIOError::new_err(error.to_string()))?;
    if !metadata.is_file() {
        return Err(PyValueError::new_err("catalog path must be a regular file"));
    }
    if metadata.len() > MAX_CATALOG_JSON_BYTES as u64 {
        return Err(PyValueError::new_err(format!(
            "catalog JSON exceeds {MAX_CATALOG_JSON_BYTES} bytes"
        )));
    }
    let mut bytes = Vec::with_capacity(MAX_CATALOG_JSON_BYTES);
    file.take(MAX_CATALOG_JSON_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| PyIOError::new_err(error.to_string()))?;
    if bytes.len() > MAX_CATALOG_JSON_BYTES {
        return Err(PyValueError::new_err(format!(
            "catalog JSON exceeds {MAX_CATALOG_JSON_BYTES} bytes"
        )));
    }
    let catalog = AssetCatalog::from_json_slice(&bytes).map_err(|error| error_to_python(&error))?;
    Ok((catalog, parent))
}

/// Load and validate a versioned catalog from a bounded regular JSON file.
#[pyfunction]
fn load_catalog(py: Python<'_>, path: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let path = path_buf(py, path)?;
    let (catalog, _) = py.detach(move || read_catalog(&path))?;
    Ok(json_value(py, &catalog)?.unbind())
}

/// List catalog assets in the same stable shape and order as `simforge catalog list`.
#[pyfunction]
fn catalog_assets(py: Python<'_>, path: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let path = path_buf(py, path)?;
    let (catalog, _) = py.detach(move || read_catalog(&path))?;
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
    Ok(json_value(py, &assets)?.unbind())
}

/// Instantiate one catalog asset, resolving `$path` against the catalog's canonical parent.
#[pyfunction]
#[pyo3(signature = (path, asset, params=None))]
fn catalog_recipe(
    py: Python<'_>,
    path: &Bound<'_, PyAny>,
    asset: &str,
    params: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    let path = path_buf(py, path)?;
    let params = match params {
        Some(value) if !value.is_none() => {
            parse_value::<BTreeMap<String, serde_json::Value>>(value, MAX_RECIPE_JSON_BYTES)?
        }
        _ => BTreeMap::new(),
    };
    let asset = asset.to_owned();
    let recipe = py.detach(move || {
        let (catalog, base_dir) = read_catalog(&path)?;
        catalog
            .instantiate(&asset, &params, &base_dir)
            .map_err(|error| error_to_python(&error))
    })?;
    Ok(json_value(py, &recipe)?.unbind())
}

fn json_value<'py>(py: Python<'py>, value: &impl Serialize) -> PyResult<Bound<'py, PyAny>> {
    let json =
        serde_json::to_string(value).map_err(|error| PyValueError::new_err(error.to_string()))?;
    py.import("json")?.call_method1("loads", (json,))
}

fn output_format(name: &str) -> PyResult<OutputFormat> {
    name.parse::<OutputFormat>()
        .map_err(|error| UnsupportedError::new_err(error.to_string()))
}

fn generation_formats(formats: Option<Vec<String>>) -> PyResult<Vec<OutputFormat>> {
    formats
        .unwrap_or_else(|| vec!["obj".to_owned()])
        .iter()
        .map(|format| output_format(format))
        .collect()
}

fn verify_formats(formats: Option<&Bound<'_, PyAny>>) -> PyResult<Option<Vec<OutputFormat>>> {
    use pyo3::types::PyListMethods;

    let Some(formats) = formats else {
        return Ok(None);
    };
    if formats.is_none() {
        return Ok(None);
    }
    let formats = formats
        .cast::<PyList>()
        .map_err(|_| InvalidRecipeError::new_err("formats must be a list of strings"))?;
    formats
        .iter()
        .map(|format| {
            let format = format
                .cast::<PyString>()
                .map_err(|_| InvalidRecipeError::new_err("formats must be a list of strings"))?
                .to_str()?;
            output_format(format)
        })
        .collect::<PyResult<Vec<_>>>()
        .map(Some)
}

/// Validate a versioned recipe supplied as JSON text or a JSON-compatible mapping.
#[pyfunction]
#[pyo3(signature = (recipe))]
fn validate_recipe(py: Python<'_>, recipe: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let limits = GenerationLimits::default();
    recipe
        .validate(&limits)
        .map_err(|error| error_to_python(&error))?;
    let result = serde_json::json!({
        "valid": true,
        "schema_version": recipe.schema_version,
        "name": recipe.name,
        "generator": recipe.generator,
        "objects": recipe.objects.len(),
        "recipe_hash": recipe
            .canonical_hash()
            .map_err(|error| error_to_python(&error))?,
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
#[pyo3(signature = (graph, seed=0, *, cancellation=None))]
fn evaluate_graph(
    py: Python<'_>,
    graph: &Bound<'_, PyAny>,
    seed: u64,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let graph = parse_json(&recipe_json(graph)?)?;
    let limits = GenerationLimits::default();
    let cancellation = cancellation_token(cancellation);
    let mesh = py
        .detach(move || {
            simforge_native::evaluate_graph_cancellable(&graph, Seed(seed), &limits, &cancellation)
        })
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &mesh)?.unbind())
}

/// Generate a batch of native assets and return their verified manifests.
#[pyfunction]
#[pyo3(signature = (recipe, output_dir, formats=None, seed=0, count=1, use_cache=true, *, cancellation=None))]
// Preserve every existing positional parameter; cancellation is keyword-only.
#[allow(clippy::too_many_arguments)]
fn generate(
    py: Python<'_>,
    recipe: &Bound<'_, PyAny>,
    output_dir: PathBuf,
    formats: Option<Vec<String>>,
    seed: u64,
    count: u32,
    use_cache: bool,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let formats = generation_formats(formats)?;
    let cancellation = cancellation_token(cancellation);
    let records = py
        .detach(move || {
            let mut engine = Engine::new();
            engine.register(Box::new(NativeGenerator::new()))?;
            engine.generate_cancellable(
                &recipe,
                &GenerateOptions {
                    output_dir,
                    formats,
                    seed: Seed(seed),
                    count,
                    use_cache,
                    limits: GenerationLimits::default(),
                },
                &cancellation,
            )
        })
        .map_err(|error| error_to_python(&error))?;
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

/// Verify a delivered directory or manifest without modifying its files.
#[pyfunction(name = "_verify_artifacts")]
#[pyo3(signature = (path, formats=None, max_bytes=4_294_967_296, *, cancellation=None))]
fn py_verify_artifacts(
    py: Python<'_>,
    path: &Bound<'_, PyAny>,
    formats: Option<&Bound<'_, PyAny>>,
    max_bytes: u64,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let path = path_buf(py, path)?;
    let formats = verify_formats(formats)?;
    let cancellation = cancellation_token(cancellation);
    let report = py
        .detach(move || {
            let options = VerifyOptions {
                limits: GenerationLimits {
                    max_artifact_bytes: max_bytes,
                    ..GenerationLimits::default()
                },
                expected_formats: formats,
            };
            simforge_engine::verify_artifacts_cancellable(path, &options, &cancellation)
        })
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &report)?.unbind())
}

/// Analyze a native recipe without exporting artifacts or writing files.
#[pyfunction(name = "_analyze_recipe")]
#[pyo3(signature = (recipe, seed=0, *, cancellation=None))]
fn py_analyze_recipe(
    py: Python<'_>,
    recipe: &Bound<'_, PyAny>,
    seed: u64,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let limits = GenerationLimits::default();
    let cancellation = cancellation_token(cancellation);
    let analysis = py
        .detach(move || {
            simforge_native::analyze_cancellable(&recipe, Seed(seed), &limits, &cancellation)
        })
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &analysis)?.unbind())
}

#[pyfunction(name = "_mesh_quality")]
#[pyo3(signature = (mesh, *, cancellation=None))]
fn py_mesh_quality(
    py: Python<'_>,
    mesh: &Bound<'_, PyAny>,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let mesh: Mesh = parse_value(mesh, MAX_JSON_INPUT_BYTES)?;
    let limits = GenerationLimits::default();
    let cancellation = cancellation_token(cancellation);
    let report = py
        .detach(move || simforge_native::mesh_quality_cancellable(&mesh, &limits, &cancellation))
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &report)?.unbind())
}

#[pyfunction(name = "_analyze_recipe_quality")]
#[pyo3(signature = (recipe, seed=0, *, cancellation=None))]
fn py_analyze_recipe_quality(
    py: Python<'_>,
    recipe: &Bound<'_, PyAny>,
    seed: u64,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let recipe = parse_recipe(recipe)?;
    let limits = GenerationLimits::default();
    let cancellation = cancellation_token(cancellation);
    let report = py
        .detach(move || {
            simforge_native::analyze_quality_cancellable(
                &recipe,
                Seed(seed),
                &limits,
                &cancellation,
            )
        })
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &report)?.unbind())
}

#[pyfunction(name = "_generate_batch")]
#[pyo3(signature = (batch, output_dir, formats=None, use_cache=true, *, cancellation=None))]
fn py_generate_batch(
    py: Python<'_>,
    batch: &Bound<'_, PyAny>,
    output_dir: &Bound<'_, PyAny>,
    formats: Option<Vec<String>>,
    use_cache: bool,
    cancellation: Option<PyRef<'_, PyCancellationToken>>,
) -> PyResult<Py<PyAny>> {
    let batch: GenerationBatch = parse_value(batch, MAX_BATCH_JSON_INPUT_BYTES)?;
    let output_dir = path_buf(py, output_dir)?;
    let formats = generation_formats(formats)?;
    let options = BatchOptions {
        output_dir,
        formats,
        use_cache,
        limits: GenerationLimits::default(),
    };
    let cancellation = cancellation_token(cancellation);
    let results = py
        .detach(move || {
            let mut engine = Engine::new();
            engine.register(Box::new(NativeGenerator::new()))?;
            engine.generate_batch_cancellable(&batch, &options, &cancellation)
        })
        .map_err(|error| error_to_python(&error))?;
    Ok(json_value(py, &results)?.unbind())
}

#[pymodule(name = "_simforge")]
fn simforge(module: &Bound<'_, PyModule>) -> PyResult<()> {
    use pyo3::types::PyModuleMethods;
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
    module.add_class::<PyCancellationToken>()?;
    module.add_function(wrap_pyfunction!(validate_recipe, module)?)?;
    module.add_function(wrap_pyfunction!(load_catalog, module)?)?;
    module.add_function(wrap_pyfunction!(catalog_assets, module)?)?;
    module.add_function(wrap_pyfunction!(catalog_recipe, module)?)?;
    module.add_function(wrap_pyfunction!(generate, module)?)?;
    module.add_function(wrap_pyfunction!(capabilities, module)?)?;
    module.add_function(wrap_pyfunction!(evaluate_graph, module)?)?;
    module.add_function(wrap_pyfunction!(py_verify_artifacts, module)?)?;
    module.add_function(wrap_pyfunction!(py_analyze_recipe, module)?)?;
    module.add_function(wrap_pyfunction!(py_mesh_quality, module)?)?;
    module.add_function(wrap_pyfunction!(py_analyze_recipe_quality, module)?)?;
    module.add_function(wrap_pyfunction!(py_generate_batch, module)?)?;
    Ok(())
}
