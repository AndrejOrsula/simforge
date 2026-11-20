//! Input closure discovery for Blender imports.
//!
//! The source file and parseable sidecars are resolved without invoking external
//! loaders. Blender then imports each source in its owning session so file paths
//! resolved by Blender (notably images and cache files) join the closure.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::{fmt, mem, path, result, str};

use crate::blender_generator;
use crate::resources::{self, BlenderOperations, MaterialSource, ModifierSpec};
use blr::error::BlError;
use blr::pyo3::exceptions::{PyRuntimeError, PyValueError};
use blr::pyo3::prelude::*;
use blr::pyo3::types::PyDict;
use blr::{BlendProject, BlenderSession};
use serde_json::Value;
use simforge_core::{AssetRecipe, Error, GeometrySource, Result};

const MAX_METADATA_BYTES: u64 = 16 * 1024 * 1024;
const GLB_HEADER_BYTES: u64 = 12;
const GLB_CHUNK_HEADER_BYTES: u64 = 8;
const MAX_DISCOVERED_FILES: usize = 16_384;
const MAX_DIRECTORY_ENTRIES: usize = 100_000;
const MAX_NESTED_BLEND_DEPTH: usize = 64;
const MAX_NESTED_BLEND_BYTES: u64 = 1024 * 1024 * 1024;
const USD_EXTENSIONS: &[&str] = &["usd", "usda", "usdc", "usdz"];
const NO_SIDECAR_EXTENSIONS: &[&str] = &[
    "usd", "usda", "usdc", "usdz", "abc", "fbx", "ply", "stl", "svg",
];

#[derive(Default)]
struct OperationResources {
    declared_paths: BTreeSet<PathBuf>,
    main_paths: BTreeSet<PathBuf>,
    groups: BTreeSet<(PathBuf, String)>,
    materials: BTreeSet<(PathBuf, String)>,
}

/// Return canonical regular files that may affect a Blender recipe.
///
/// Metadata parsers cover glTF URIs and OBJ/MTL texture references. Blender's
/// own importer resolves the remaining supported formats and contributes paths
/// from images, libraries, movie clips, sounds, fonts, volumes, and caches.
/// Sidecar formats are parsed with bounded metadata reads. Blender-resolved
/// datablocks and `OpenUSD`'s resolver discover transitive references.
pub(crate) fn input_files(session: &BlenderSession, recipe: &AssetRecipe) -> Result<Vec<PathBuf>> {
    blender_generator::disable_scripts_auto_execute(session)?;
    resources::validate(recipe)?;
    let mut files = BTreeSet::new();
    let mut imports = BTreeSet::new();
    collect_recipe_imports(session, recipe, &mut files, &mut imports)?;

    let operations = resources::parse_operations(recipe)?;
    let op_resources = operations
        .as_ref()
        .map(collect_operation_resources)
        .transpose()?
        .unwrap_or_default();
    files.extend(op_resources.declared_paths.iter().cloned());

    if !imports.is_empty() || !op_resources.groups.is_empty() || !op_resources.materials.is_empty()
    {
        discover_with_blender(
            session,
            &imports,
            &op_resources.groups,
            &op_resources.materials,
            &op_resources.declared_paths,
            &op_resources.main_paths,
            &mut files,
        )?;
    }

    Ok(files.into_iter().collect())
}

/// Collect canonical import paths and their sidecar or USD dependencies from `recipe`.
fn collect_recipe_imports(
    session: &BlenderSession,
    recipe: &AssetRecipe,
    files: &mut BTreeSet<PathBuf>,
    imports: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    for object in &recipe.objects {
        let GeometrySource::Import { path } = &object.geometry else {
            continue;
        };
        collect_single_import(session, path, files, imports)?;
    }
    Ok(())
}

/// Canonicalize one imported file, discover its dependencies, and verify containment.
fn collect_single_import(
    session: &BlenderSession,
    path: &Path,
    files: &mut BTreeSet<PathBuf>,
    imports: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let main = canonical_import(path)?;
    let mut dependencies = scan_import_sidecars(&main)?;
    if USD_EXTENSIONS.contains(&extension(&main).as_str()) {
        scan_usd(session, &main, &mut dependencies)?;
    }
    let import_dir = main.parent().expect("canonical file has a parent");
    require_import_directories(&dependencies, &[import_dir.to_path_buf()])?;
    files.insert(main.clone());
    files.extend(dependencies);
    imports.insert(main);
    Ok(())
}

/// Collect declared resource paths and referenced datablock targets from `operations`.
fn collect_operation_resources(operations: &BlenderOperations) -> Result<OperationResources> {
    let mut result = OperationResources::default();
    collect_declared_resource_paths(operations, &mut result)?;
    collect_modifier_resource_groups(operations, &mut result.groups);
    collect_material_resource_targets(operations, &mut result);
    Ok(result)
}

/// Canonicalize main resource paths and their declared dependencies.
fn collect_declared_resource_paths(
    operations: &BlenderOperations,
    result: &mut OperationResources,
) -> Result<()> {
    for resource in operations.resources.values() {
        let resource_path = canonical_file(&resource.path)?;
        result.declared_paths.insert(resource_path.clone());
        result.main_paths.insert(resource_path);
        for path in &resource.dependencies {
            result.declared_paths.insert(canonical_file(path)?);
        }
    }
    Ok(())
}

/// Collect geometry-node group references from object modifiers.
fn collect_modifier_resource_groups(
    operations: &BlenderOperations,
    groups: &mut BTreeSet<(PathBuf, String)>,
) {
    for object in operations.objects.values() {
        for modifier in &object.modifiers {
            if let ModifierSpec::GeometryNodes {
                resource, group, ..
            } = modifier
            {
                groups.insert((operations.resources[resource].path.clone(), group.clone()));
            }
        }
    }
}

/// Collect library materials and shader groups referenced by objects and materials.
fn collect_material_resource_targets(
    operations: &BlenderOperations,
    result: &mut OperationResources,
) {
    // Named sources resolve to entries of `operations.materials`, which are visited here.
    let material_sources = operations
        .objects
        .values()
        .filter_map(|object| object.material.as_ref())
        .chain(operations.materials.values());
    for source in material_sources {
        match source {
            MaterialSource::Library { resource, material } => {
                result.materials.insert((
                    operations.resources[resource].path.clone(),
                    material.clone(),
                ));
            }
            MaterialSource::ShaderGroup {
                resource, group, ..
            } => {
                result
                    .groups
                    .insert((operations.resources[resource].path.clone(), group.clone()));
            }
            MaterialSource::Named { .. } => {}
        }
    }
}

/// Parse sidecars and reject escapes before any external importer loads them.
fn scan_import_sidecars(main: &Path) -> Result<BTreeSet<PathBuf>> {
    let main = canonical_file(main)?;
    let import_dir = main.parent().expect("canonical file has a parent");
    let mut files = BTreeSet::new();
    scan_sidecars_by_extension(&main, &mut files)?;
    require_import_directories(&files, &[import_dir.to_path_buf()])?;
    Ok(files)
}

/// Scan format-specific sidecar metadata for `main` when supported.
fn scan_sidecars_by_extension(main: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    match extension(main).as_str() {
        "gltf" => scan_gltf(main, files),
        "glb" => scan_glb(main, files),
        "obj" => scan_obj(main, files),
        ext if NO_SIDECAR_EXTENSIONS.contains(&ext) => Ok(()),
        ext => Err(Error::Unsupported(format!(
            "Blender input dependency closure is not supported for .{ext}"
        ))),
    }
}

/// Verify that every path in `paths` lies inside one of `directories`.
fn require_import_directories<'a>(
    paths: impl IntoIterator<Item = &'a PathBuf>,
    directories: &[PathBuf],
) -> Result<()> {
    for path in paths {
        require_import_directory(path, directories)?;
    }
    Ok(())
}

fn require_import_directory(path: &Path, directories: &[PathBuf]) -> Result<()> {
    if directories
        .iter()
        .any(|directory| path.starts_with(directory))
    {
        return Ok(());
    }
    Err(Error::Unsupported(format!(
        "Blender import dependency {} is outside allowed import directories {directories:?}",
        path.display()
    )))
}

fn discover_with_blender(
    session: &BlenderSession,
    imports: &BTreeSet<PathBuf>,
    resource_groups: &BTreeSet<(PathBuf, String)>,
    resource_materials: &BTreeSet<(PathBuf, String)>,
    declared_resource_paths: &BTreeSet<PathBuf>,
    resource_main_paths: &BTreeSet<PathBuf>,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    if !resource_groups.is_empty() || !resource_materials.is_empty() {
        discover_resource_dependencies(
            session,
            resource_groups,
            resource_materials,
            declared_resource_paths,
            resource_main_paths,
            files,
        )?;
    }

    if !imports.is_empty() {
        discover_import_dependencies(session, imports, files)?;
    }
    Ok(())
}

/// Load referenced resource datablocks in an empty project and verify their dependency closure.
fn discover_resource_dependencies(
    session: &BlenderSession,
    resource_groups: &BTreeSet<(PathBuf, String)>,
    resource_materials: &BTreeSet<(PathBuf, String)>,
    declared_resource_paths: &BTreeSet<PathBuf>,
    resource_main_paths: &BTreeSet<PathBuf>,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    with_empty_project(session, |project| {
        append_resource_datablocks(session, project, resource_groups, resource_materials)?;
        collect_verified_resource_paths(
            session,
            declared_resource_paths,
            resource_main_paths,
            files,
        )
    })
}

/// Append referenced node groups and materials into `project`.
fn append_resource_datablocks(
    session: &BlenderSession,
    project: &BlendProject,
    resource_groups: &BTreeSet<(PathBuf, String)>,
    resource_materials: &BTreeSet<(PathBuf, String)>,
) -> Result<()> {
    for (path, group) in resource_groups {
        blender_generator::disable_scripts_auto_execute(session)?;
        project
            .append_node_groups(path, &[group.as_str()])
            .map_err(backend)?;
    }
    for (path, material) in resource_materials {
        blender_generator::disable_scripts_auto_execute(session)?;
        project
            .append_materials(path, &[material.as_str()])
            .map_err(backend)?;
    }
    Ok(())
}

/// Discover resource datablock paths and verify every resolved dependency was declared.
fn collect_verified_resource_paths(
    session: &BlenderSession,
    declared_resource_paths: &BTreeSet<PathBuf>,
    resource_main_paths: &BTreeSet<PathBuf>,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let mut paths = discover_blender_paths(session)?;
    let nested_seeds = canonical_files(&paths)?
        .into_iter()
        .filter(|path| extension(path) == "blend" && !resource_main_paths.contains(path))
        .collect::<BTreeSet<_>>();
    paths.extend(discover_nested_blend_paths(session, &nested_seeds, None)?);
    for path in paths {
        let path = canonical_file(&path)?;
        if !declared_resource_paths.contains(&path) {
            return Err(Error::Unsupported(format!(
                "Blender resource references undeclared dependency {}",
                path.display()
            )));
        }
        files.insert(path);
    }
    Ok(())
}

/// Import recipe sources in an empty project and verify resolved dependencies stay confined.
fn discover_import_dependencies(
    session: &BlenderSession,
    imports: &BTreeSet<PathBuf>,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let import_dirs = imports
        .iter()
        .map(|path| {
            path.parent()
                .expect("canonical file has a parent")
                .to_path_buf()
        })
        .collect::<Vec<_>>();
    with_empty_project(session, |project| {
        import_sources_into_project(session, project, imports)?;
        collect_verified_import_paths(session, &import_dirs, files)
    })
}

/// Import each source file into `project` with script auto-execution disabled.
fn import_sources_into_project(
    session: &BlenderSession,
    project: &BlendProject,
    imports: &BTreeSet<PathBuf>,
) -> Result<()> {
    for path in imports {
        blender_generator::disable_scripts_auto_execute(session)?;
        project.import_default(path).map_err(backend)?;
    }
    Ok(())
}

/// Discover Blender-resolved import paths, follow nested `.blend` libraries, and enforce containment.
fn collect_verified_import_paths(
    session: &BlenderSession,
    import_dirs: &[PathBuf],
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let mut paths = discover_blender_paths(session)?;
    let canonical_paths = canonical_files(&paths)?;
    require_import_directories(&canonical_paths, import_dirs)?;
    let nested_seeds = canonical_paths
        .into_iter()
        .filter(|path| extension(path) == "blend")
        .collect::<BTreeSet<_>>();
    paths.extend(discover_nested_blend_paths(
        session,
        &nested_seeds,
        Some(import_dirs),
    )?);
    for path in paths {
        let path = canonical_file(&path)?;
        require_import_directory(&path, import_dirs)?;
        files.insert(path);
    }
    Ok(())
}

/// Canonicalize every path in `paths` as a regular file.
fn canonical_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    paths.iter().map(|path| canonical_file(path)).collect()
}

fn with_empty_project<T>(
    session: &BlenderSession,
    operation: impl FnOnce(&BlendProject) -> Result<T>,
) -> Result<T> {
    let project = BlendProject::empty(session).map_err(backend)?;
    let result = operation(&project);
    // Restoring an empty project also runs when an importer or closure check fails.
    let reset = BlendProject::empty(session).map_err(backend);
    match (result, reset) {
        (Err(error), _) | (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(_)) => Ok(value),
    }
}

const BLENDER_DATA_COLLECTIONS: &[&str] = &[
    "images",
    "libraries",
    "movieclips",
    "sounds",
    "fonts",
    "volumes",
    "cache_files",
];

fn discover_blender_paths(session: &BlenderSession) -> Result<Vec<PathBuf>> {
    let raw_paths = session
        .with_python(|access| collect_bpy_filepaths(access.raw_python()))
        .map_err(backend)?;
    let mut paths = Vec::new();
    for raw in raw_paths {
        paths.extend(expand_udim(&raw)?);
    }
    Ok(paths)
}

/// Collect resolved non-packed datablock file paths across Blender's data collections.
fn collect_bpy_filepaths(py: Python<'_>) -> result::Result<Vec<String>, BlError> {
    let bpy = py.import("bpy")?;
    let data = bpy.getattr("data")?;
    let bpy_path = bpy.getattr("path")?;
    let mut paths = Vec::new();
    for collection_name in BLENDER_DATA_COLLECTIONS {
        collect_collection_filepaths(py, &data, &bpy_path, collection_name, &mut paths)?;
    }
    Ok(paths)
}

/// Collect resolved file paths from one Blender datablock collection.
fn collect_collection_filepaths(
    py: Python<'_>,
    data: &Bound<'_, PyAny>,
    bpy_path: &Bound<'_, PyAny>,
    collection_name: &str,
    paths: &mut Vec<String>,
) -> result::Result<(), BlError> {
    for block in data.getattr(collection_name)?.try_iter()? {
        let block = block?;
        if let Some(resolved) = resolve_bpy_block_path(py, bpy_path, &block)? {
            paths.push(resolved);
        }
    }
    Ok(())
}

/// Resolve one Blender datablock's external filepath unless it is blank or packed.
fn resolve_bpy_block_path(
    py: Python<'_>,
    bpy_path: &Bound<'_, PyAny>,
    block: &Bound<'_, PyAny>,
) -> result::Result<Option<String>, BlError> {
    let raw = block.getattr("filepath")?.extract::<String>()?;
    if raw.trim().is_empty() || is_packed_datablock(block)? {
        return Ok(None);
    }
    let resolved = abspath_with_optional_library(py, bpy_path, block, &raw)?;
    if resolved.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(resolved))
    }
}

/// Return true if `block` holds an embedded packed file.
fn is_packed_datablock(block: &Bound<'_, PyAny>) -> result::Result<bool, BlError> {
    Ok(block.hasattr("packed_file")? && !block.getattr("packed_file")?.is_none())
}

/// Resolve `raw` via `bpy.path.abspath`, passing `block.library` when present.
fn abspath_with_optional_library(
    py: Python<'_>,
    bpy_path: &Bound<'_, PyAny>,
    block: &Bound<'_, PyAny>,
    raw: &str,
) -> result::Result<String, BlError> {
    if block.hasattr("library")? && !block.getattr("library")?.is_none() {
        let kwargs = PyDict::new(py);
        kwargs.set_item("library", block.getattr("library")?)?;
        Ok(bpy_path
            .call_method("abspath", (raw,), Some(&kwargs))?
            .extract::<String>()?)
    } else {
        Ok(bpy_path
            .call_method1("abspath", (raw,))?
            .extract::<String>()?)
    }
}

/// Embedded Blender Python that walks nested `.blend` libraries. It reads the
/// `roots`, `allowed_directories`, `max_depth`, `max_files` and `max_bytes` globals
/// and leaves sorted dependency paths in `outputs`.
const NESTED_BLEND_SCANNER: &str = r"
import bpy
import os

def _simforge_check_path(path):
    resolved = os.path.realpath(path)
    if allowed_directories is not None and not any(
        os.path.commonpath((resolved, directory)) == directory
        for directory in allowed_directories
    ):
        raise RuntimeError('Blender import dependency ' + resolved
                           + ' is outside allowed import directories '
                           + repr(allowed_directories))
    return resolved

def _simforge_resolve(owner, raw, library=None):
    if not raw:
        return None
    if library is not None:
        return bpy.path.abspath(raw, library=library)
    if raw.startswith('//'):
        return os.path.normpath(os.path.join(os.path.dirname(owner), raw[2:]))
    if os.path.isabs(raw):
        return os.path.normpath(raw)
    return os.path.normpath(os.path.join(os.path.dirname(owner), raw))

queue = [(path, 0) for path in roots]
visited = set()
outputs = set()
total_bytes = 0
total_ids = 0
while queue:
    owner, depth = queue.pop()
    owner = _simforge_check_path(owner)
    if owner in visited:
        continue
    if depth > max_depth or len(visited) >= max_files:
        raise RuntimeError('nested Blender library depth or file limit exceeded')
    stat = os.stat(owner)
    if not os.path.isfile(owner):
        raise RuntimeError('nested Blender library is not a regular file: ' + owner)
    total_bytes += stat.st_size
    if total_bytes > max_bytes:
        raise RuntimeError('nested Blender library bytes exceed 1 GiB')
    visited.add(owner)
    with bpy.data.libraries.load(owner, link=True) as (data_from, data_to):
        library_names = list(data_from.libraries)
        # `data_from.libraries` yields library names, so this pre-check
        # catches only a name that is itself an escaping path. The check
        # after linking, on each library's stored `filepath`, is the guard.
        for library in library_names:
            resolved = _simforge_resolve(owner, getattr(library, 'filepath', library))
            if resolved:
                _simforge_check_path(resolved)
        data_to.libraries = library_names
        categories = ('images', 'movieclips', 'sounds', 'fonts', 'volumes', 'cache_files')
        for category in categories:
            names = list(getattr(data_from, category))
            total_ids += len(names)
            if total_ids > max_files:
                raise RuntimeError('nested Blender library datablock limit exceeded')
            setattr(data_to, category, names)
    for library in data_to.libraries:
        raw = library.filepath
        resolved = _simforge_resolve(owner, raw)
        if resolved:
            _simforge_check_path(resolved)
            outputs.add(resolved)
            queue.append((resolved, depth + 1))
    for category in categories:
        for block in getattr(data_to, category):
            raw = block.filepath
            if not raw or (hasattr(block, 'packed_file') and block.packed_file is not None):
                continue
            resolved = _simforge_resolve(owner, raw, getattr(block, 'library', None))
            if resolved:
                _simforge_check_path(resolved)
                outputs.add(resolved)
            if len(outputs) > max_files:
                raise RuntimeError('nested Blender dependency file limit exceeded')
outputs = sorted(outputs)
";

fn discover_nested_blend_paths(
    session: &BlenderSession,
    roots: &BTreeSet<PathBuf>,
    allowed_directories: Option<&[PathBuf]>,
) -> Result<Vec<PathBuf>> {
    if roots.is_empty() {
        return Ok(Vec::new());
    }
    let roots = path_strings(roots.iter());
    let allowed_directories = allowed_directories.map(|dirs| path_strings(dirs.iter()));
    blender_generator::disable_scripts_auto_execute(session)?;
    let discovered = session
        .with_python(|access| {
            run_nested_blend_scanner(access.raw_python(), &roots, allowed_directories.as_deref())
        })
        .map_err(backend)?;
    Ok(discovered.into_iter().map(PathBuf::from).collect())
}

/// Convert path references into owned lossy UTF-8 strings for Python bindings.
fn path_strings<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> Vec<String> {
    paths
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// Execute `NESTED_BLEND_SCANNER` in Blender Python and extract sorted `outputs`.
fn run_nested_blend_scanner(
    py: Python<'_>,
    roots: &[String],
    allowed_directories: Option<&[String]>,
) -> result::Result<Vec<String>, BlError> {
    let globals = nested_blend_scanner_globals(py, roots, allowed_directories)?;
    py.import("builtins")?
        .call_method1("exec", (NESTED_BLEND_SCANNER, globals.clone()))?;
    Ok(globals
        .get_item("outputs")?
        .ok_or_else(|| {
            PyRuntimeError::new_err("nested Blender dependency scanner returned no result")
        })?
        .extract::<Vec<String>>()?)
}

/// Build the Python globals dictionary consumed by `NESTED_BLEND_SCANNER`.
fn nested_blend_scanner_globals<'py>(
    py: Python<'py>,
    roots: &[String],
    allowed_directories: Option<&[String]>,
) -> result::Result<Bound<'py, PyDict>, BlError> {
    let globals = PyDict::new(py);
    globals.set_item("roots", roots)?;
    globals.set_item("allowed_directories", allowed_directories)?;
    globals.set_item("max_depth", MAX_NESTED_BLEND_DEPTH)?;
    globals.set_item("max_files", MAX_DISCOVERED_FILES)?;
    globals.set_item("max_bytes", MAX_NESTED_BLEND_BYTES)?;
    Ok(globals)
}

struct PxUsdModules<'py> {
    usd: Bound<'py, PyModule>,
    sdf: Bound<'py, PyModule>,
    ar: Bound<'py, PyModule>,
    utils: Bound<'py, PyModule>,
}

impl<'py> PxUsdModules<'py> {
    /// Import the `pxr` modules required for `OpenUSD` dependency closure discovery.
    fn import(py: Python<'py>) -> result::Result<Self, BlError> {
        Ok(Self {
            usd: py.import("pxr.Usd")?,
            sdf: py.import("pxr.Sdf")?,
            ar: py.import("pxr.Ar")?,
            utils: py.import("pxr.UsdUtils")?,
        })
    }
}

fn scan_usd(session: &BlenderSession, root: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    blender_generator::disable_scripts_auto_execute(session)?;
    let paths = discover_usd_paths(session, root)?;
    record_usd_paths(&paths, files)
}

/// Run `OpenUSD` dependency discovery in Blender Python and map missing-binding errors.
fn discover_usd_paths(session: &BlenderSession, root: &Path) -> Result<Vec<String>> {
    match session.with_python(|access| collect_usd_closure(access.raw_python(), root)) {
        Ok(paths) => Ok(paths),
        Err(error) if error.to_string().contains("No module named 'pxr") => {
            Err(Error::Unsupported(
                "USD dependency discovery requires usd-core Python bindings in the Blender runtime"
                    .into(),
            ))
        }
        Err(error) => Err(backend(error)),
    }
}

/// Compute and resolve all `OpenUSD` dependency paths starting from `root`.
fn collect_usd_closure(py: Python<'_>, root: &Path) -> result::Result<Vec<String>, BlError> {
    let pxr = PxUsdModules::import(py)?;
    let resolver = pxr.ar.getattr("GetResolver")?.call0()?;
    let stage = open_usd_stage(&pxr.usd, root)?;
    let closure = compute_usd_dependencies(&pxr, &stage)?;
    collect_usd_closure_groups(&resolver, &closure)
}

/// Open a USD stage at `root`, returning an error when `Usd.Stage.Open` yields `None`.
fn open_usd_stage<'py>(
    usd: &Bound<'py, PyModule>,
    root: &Path,
) -> result::Result<Bound<'py, PyAny>, BlError> {
    let stage = usd
        .getattr("Stage")?
        .getattr("Open")?
        .call1((root.to_string_lossy().as_ref(),))?;
    if stage.is_none() {
        return Err(BlError::PyError(PyValueError::new_err(format!(
            "USD stage cannot be opened: {}",
            root.display()
        ))));
    }
    Ok(stage)
}

/// Invoke `UsdUtils.ComputeAllDependencies` for `stage`'s root layer.
fn compute_usd_dependencies<'py>(
    pxr: &PxUsdModules<'py>,
    stage: &Bound<'py, PyAny>,
) -> result::Result<Bound<'py, PyAny>, BlError> {
    let root_identifier = stage
        .call_method0("GetRootLayer")?
        .getattr("identifier")?
        .extract::<String>()?;
    let asset = pxr.sdf.getattr("AssetPath")?.call1((root_identifier,))?;
    Ok(pxr
        .utils
        .getattr("ComputeAllDependencies")?
        .call1((asset,))?)
}

/// Validate the three-tuple returned by `ComputeAllDependencies` and resolve groups 0 and 1.
fn collect_usd_closure_groups(
    resolver: &Bound<'_, PyAny>,
    closure: &Bound<'_, PyAny>,
) -> result::Result<Vec<String>, BlError> {
    let mut paths = Vec::new();
    for (index, group) in closure.try_iter()?.enumerate() {
        if index > 2 {
            return Err(BlError::PyError(PyValueError::new_err(
                "ComputeAllDependencies returned an unexpected tuple",
            )));
        }
        let group = group?;
        if index == 2 {
            if group.try_iter()?.next().is_some() {
                return Err(BlError::PyError(PyValueError::new_err(
                    "USD dependency closure has unresolved assets",
                )));
            }
            continue;
        }
        collect_usd_group_paths(resolver, &group, &mut paths)?;
    }
    Ok(paths)
}

/// Resolve each non-empty asset identifier in a dependency group with `resolver`.
fn collect_usd_group_paths(
    resolver: &Bound<'_, PyAny>,
    group: &Bound<'_, PyAny>,
    paths: &mut Vec<String>,
) -> result::Result<(), BlError> {
    for item in group.try_iter()? {
        let item = item?;
        let asset_identifier = usd_asset_identifier(&item)?;
        if asset_identifier.is_empty() {
            continue;
        }
        paths.push(resolve_usd_asset(resolver, &asset_identifier)?);
    }
    Ok(())
}

/// Extract an identifier string from a `ComputeAllDependencies` item.
fn usd_asset_identifier(item: &Bound<'_, PyAny>) -> result::Result<String, BlError> {
    if item.hasattr("GetIdentifier")? {
        return Ok(item.call_method0("GetIdentifier")?.extract::<String>()?);
    }
    for attr in ["identifier", "path", "realPath"] {
        if item.hasattr(attr)? {
            return Ok(item.getattr(attr)?.extract::<String>()?);
        }
    }
    Ok(item.str()?.to_string())
}

/// Resolve a single USD asset identifier using `Ar.Resolver.Resolve`.
fn resolve_usd_asset(
    resolver: &Bound<'_, PyAny>,
    asset_identifier: &str,
) -> result::Result<String, BlError> {
    let asset_result = resolver.call_method1("Resolve", (asset_identifier,))?;
    let resolved_path = asset_result.to_string();
    if resolved_path.is_empty() {
        return Err(BlError::PyError(PyValueError::new_err(format!(
            "USD dependency cannot be resolved: {asset_identifier}"
        ))));
    }
    Ok(resolved_path)
}

/// Canonicalize resolved USD file paths and enforce `MAX_DISCOVERED_FILES`.
fn record_usd_paths(paths: &[String], files: &mut BTreeSet<PathBuf>) -> Result<()> {
    for raw in paths {
        // OpenUSD's package resolver renders an internal asset as
        // `/archive.usdz[member/path]`; hash the enclosing archive itself.
        let path = canonical_file(Path::new(usd_enclosing_file(raw)))?;
        files.insert(path);
        if files.len() > MAX_DISCOVERED_FILES {
            return Err(Error::Unsupported(format!(
                "USD dependency closure exceeds {MAX_DISCOVERED_FILES} files"
            )));
        }
    }
    Ok(())
}

/// The file holding a resolved USD asset: the outermost archive for a `/archive.usdz[member]`
/// package path, otherwise the path itself. The package bracket is the one matching the final
/// `]`, so brackets in directory names and nested `[inner.usdz[member]]` paths stay intact.
fn usd_enclosing_file(raw: &str) -> &str {
    if !raw.ends_with(']') {
        return raw;
    }
    let bytes = raw.as_bytes();
    let escaped = |index: usize| index > 0 && bytes[index - 1] == b'\\';
    let mut depth = 0usize;
    for index in (0..bytes.len()).rev() {
        match bytes[index] {
            b']' if !escaped(index) => depth += 1,
            b'[' if !escaped(index) => {
                let Some(remaining) = depth.checked_sub(1) else {
                    return raw;
                };
                depth = remaining;
                if depth == 0 {
                    let archive = &raw[..index];
                    return if archive.to_ascii_lowercase().ends_with(".usdz") {
                        archive
                    } else {
                        raw
                    };
                }
            }
            _ => {}
        }
    }
    raw
}

fn expand_udim(raw: &str) -> Result<Vec<PathBuf>> {
    if !raw.contains("<UDIM>") {
        return Ok(vec![canonical_file(Path::new(raw))?]);
    }
    let (parent, prefix, suffix) = parse_udim_template(raw)?;
    let mut results = collect_udim_tiles(parent, prefix, suffix)?;
    if results.is_empty() {
        return Err(Error::Unsupported(format!(
            "UDIM image has no existing tiles: {raw}"
        )));
    }
    results.sort();
    results.dedup();
    Ok(results)
}

/// Split a UDIM template path into its parent directory and filename prefix/suffix.
fn parse_udim_template(raw: &str) -> Result<(&Path, &str, &str)> {
    let template = Path::new(raw);
    let parent = template.parent().unwrap_or_else(|| Path::new("."));
    let name = template
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| Error::Unsupported(format!("invalid UDIM image path: {raw:?}")))?;
    let (prefix, suffix) = name
        .split_once("<UDIM>")
        .ok_or_else(|| Error::Unsupported(format!("invalid UDIM image path: {raw:?}")))?;
    if suffix.contains("<UDIM>") {
        return Err(Error::Unsupported(format!(
            "multiple UDIM tokens in {raw:?}"
        )));
    }
    Ok((parent, prefix, suffix))
}

/// Scan `parent` for regular files matching `prefix<1001..=2000>suffix`.
fn collect_udim_tiles(parent: &Path, prefix: &str, suffix: &str) -> Result<Vec<PathBuf>> {
    let mut results = Vec::new();
    let mut seen = 0;
    for entry in fs::read_dir(parent).map_err(|error| {
        Error::Unsupported(format!(
            "cannot enumerate UDIM directory {}: {error}",
            parent.display()
        ))
    })? {
        seen += 1;
        if seen > MAX_DIRECTORY_ENTRIES {
            return Err(Error::Unsupported(format!(
                "UDIM directory exceeds {MAX_DIRECTORY_ENTRIES} entries: {}",
                parent.display()
            )));
        }
        let entry = entry?;
        let Some(candidate) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_udim_tile_match(&candidate, prefix, suffix) {
            results.push(canonical_file(&entry.path())?);
        }
    }
    Ok(results)
}

/// Return true when `candidate` matches `prefix`, a four-digit tile in `1001..=2000`, and `suffix`.
fn is_udim_tile_match(candidate: &str, prefix: &str, suffix: &str) -> bool {
    let Some(tile) = candidate
        .strip_prefix(prefix)
        .and_then(|name| name.strip_suffix(suffix))
    else {
        return false;
    };
    tile.len() == 4
        && tile.bytes().all(|byte| byte.is_ascii_digit())
        && (1001..=2000).contains(&tile.parse::<u32>().unwrap_or(0))
}

fn backend(error: impl fmt::Display) -> Error {
    Error::Backend(format!("Blender dependency discovery failed: {error}"))
}

/// The canonical file a recipe import resolves to. Discovery scans and hashes this path, and
/// generation imports it, so relative references resolve from the same directory in both.
pub(crate) fn canonical_import(path: &Path) -> Result<PathBuf> {
    canonical_file(path)
}

fn canonical_file(path: &Path) -> Result<PathBuf> {
    let canonical = fs::canonicalize(path).map_err(|error| {
        Error::Unsupported(format!(
            "cannot resolve Blender input dependency {}: {error}",
            path.display()
        ))
    })?;
    let metadata = fs::metadata(&canonical)?;
    if !metadata.is_file() {
        return Err(Error::Unsupported(format!(
            "Blender input dependency is not a regular file: {}",
            path.display()
        )));
    }
    Ok(canonical)
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn resolve_local_uri(uri: &str, owner: &Path) -> Result<Option<PathBuf>> {
    let mut paths = resolve_local_uris(uri, owner)?;
    Ok(paths.pop())
}

fn resolve_local_uris(uri: &str, owner: &Path) -> Result<Vec<PathBuf>> {
    if uri.starts_with("data:") {
        return Ok(Vec::new());
    }
    if uri.is_empty() || uri.contains('?') || uri.contains('#') || has_uri_scheme(uri) {
        return Err(Error::Unsupported(format!(
            "external URI is not a supported local file reference: {uri:?}"
        )));
    }
    let decoded = percent_decode(uri)?;
    if has_uri_scheme(&decoded)
        || Path::new(&decoded).is_absolute()
        || decoded.starts_with(['/', '\\'])
    {
        return Err(Error::Unsupported(format!(
            "external URI must be a relative local file reference: {uri:?}"
        )));
    }
    let decoded = decoded.replace('/', path::MAIN_SEPARATOR_STR);
    let reference = Path::new(&decoded);
    let resolved = owner
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(reference);
    expand_udim(&resolved.to_string_lossy())
}

fn has_uri_scheme(uri: &str) -> bool {
    let Some((scheme, _)) = uri.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .enumerate()
            .all(|(index, ch)| ch.is_ascii_alphanumeric() || (index > 0 && "+-.".contains(ch)))
        && scheme
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
}

fn percent_decode(value: &str) -> Result<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(Error::Unsupported(format!(
                    "malformed percent escape in dependency URI {value:?}"
                )));
            }
            let high = hex_digit(bytes[index + 1]);
            let low = hex_digit(bytes[index + 2]);
            let (Some(high), Some(low)) = (high, low) else {
                return Err(Error::Unsupported(format!(
                    "malformed percent escape in dependency URI {value:?}"
                )));
            };
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    let decoded = String::from_utf8(decoded)
        .map_err(|_| Error::Unsupported(format!("dependency URI is not UTF-8: {value:?}")))?;
    if decoded.contains('\0') {
        return Err(Error::Unsupported(
            "dependency URI contains a null byte".into(),
        ));
    }
    Ok(decoded)
}

fn hex_digit(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn scan_gltf(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let bytes = read_metadata(path)?;
    let value: Value = serde_json::from_slice(&bytes)?;
    scan_gltf_value(&value, path, false, files)
}

fn scan_glb(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let value = read_glb_json(path)?;
    scan_gltf_value(&value, path, true, files)
}

/// Validate a GLB container and parse its JSON chunk.
fn read_glb_json(path: &Path) -> Result<Value> {
    let mut file = File::open(path)?;
    let file_len = file.metadata()?.len();
    validate_glb_header(&mut file, file_len, path)?;
    read_glb_json_chunk(&mut file, file_len, path)
}

/// Read and verify the 12-byte GLB header against the actual file size.
fn validate_glb_header(file: &mut File, file_len: u64, path: &Path) -> Result<()> {
    if file_len < GLB_HEADER_BYTES {
        return unsupported("truncated GLB header", path);
    }
    let mut header = [0; 12];
    file.read_exact(&mut header)?;
    let magic = u32::from_le_bytes(header[0..4].try_into().expect("fixed header"));
    let version = u32::from_le_bytes(header[4..8].try_into().expect("fixed header"));
    let declared_len = u64::from(u32::from_le_bytes(
        header[8..12].try_into().expect("fixed header"),
    ));
    if magic != 0x4654_6c67 || version != 2 || declared_len != file_len {
        return unsupported("invalid GLB header or declared length", path);
    }
    Ok(())
}

/// Read, validate, and parse the leading JSON chunk of a GLB file.
fn read_glb_json_chunk(file: &mut File, file_len: u64, path: &Path) -> Result<Value> {
    if file_len < GLB_HEADER_BYTES + GLB_CHUNK_HEADER_BYTES {
        return unsupported("GLB has no JSON chunk", path);
    }
    let mut chunk_header = [0; 8];
    file.read_exact(&mut chunk_header)?;
    let chunk_len = u64::from(u32::from_le_bytes(
        chunk_header[0..4].try_into().expect("fixed chunk"),
    ));
    let chunk_type = u32::from_le_bytes(chunk_header[4..8].try_into().expect("fixed chunk"));
    if chunk_type != 0x4e4f_534a
        || chunk_len > MAX_METADATA_BYTES
        || chunk_len > file_len - GLB_HEADER_BYTES - GLB_CHUNK_HEADER_BYTES
    {
        return unsupported("invalid or oversized GLB JSON chunk", path);
    }
    let chunk_len = usize::try_from(chunk_len)
        .map_err(|_| Error::Unsupported("GLB JSON chunk is too large for this platform".into()))?;
    let mut bytes = vec![0; chunk_len];
    file.read_exact(&mut bytes)?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// Extract buffer and image URIs from parsed glTF or GLB JSON and resolve them locally.
fn scan_gltf_value(
    value: &Value,
    path: &Path,
    is_glb: bool,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let mut uris = Vec::new();
    for section in ["buffers", "images"] {
        collect_gltf_section_uris(value, section, path, is_glb, &mut uris)?;
    }
    add_uris(path, uris, files)
}

/// Collect URIs from one glTF or GLB JSON array section and enforce buffer rules.
fn collect_gltf_section_uris<'a>(
    value: &'a Value,
    section: &str,
    path: &Path,
    is_glb: bool,
    uris: &mut Vec<&'a str>,
) -> Result<()> {
    let Some(entries) = value.get(section).and_then(Value::as_array) else {
        return Ok(());
    };
    let kind = if is_glb { "GLB" } else { "glTF" };
    for entry in entries {
        if let Some(uri) = entry.get("uri") {
            let uri = uri.as_str().ok_or_else(|| {
                Error::Unsupported(format!(
                    "{kind} {section} URI must be a string in {}",
                    path.display()
                ))
            })?;
            uris.push(uri);
        } else if section == "buffers" {
            validate_gltf_buffer_without_uri(entry, path, is_glb)?;
        }
    }
    Ok(())
}

/// Enforce glTF and GLB rules for buffer entries that omit `uri`.
fn validate_gltf_buffer_without_uri(entry: &Value, path: &Path, is_glb: bool) -> Result<()> {
    if !is_glb {
        return unsupported("glTF buffer without URI is only valid in GLB", path);
    }
    if entry.get("byteLength").and_then(Value::as_u64).is_none() {
        return unsupported("GLB buffer has no byteLength", path);
    }
    Ok(())
}

fn add_uris<'a>(
    path: &Path,
    uris: impl IntoIterator<Item = &'a str>,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    for uri in uris {
        files.extend(resolve_local_uris(uri, path)?);
    }
    Ok(())
}

fn scan_obj(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let bytes = read_metadata(path)?;
    let text = str::from_utf8(&bytes).map_err(|_| {
        Error::Unsupported(format!("OBJ metadata is not UTF-8: {}", path.display()))
    })?;
    for line in logical_lines(text) {
        // Only `call` and `mtllib` name files; other lines (object, group and material names)
        // may hold quotes or backslashes that are not OBJ quoting, so they are not tokenized.
        let directive = first_word(&line);
        if directive.eq_ignore_ascii_case("call") {
            return Err(Error::Unsupported(format!(
                "OBJ call directives can introduce undeclared files: {}",
                path.display()
            )));
        }
        if directive.eq_ignore_ascii_case("mtllib") {
            let tokens = tokenize(&line)?;
            scan_mtllib(tokens.get(1..).unwrap_or_default(), path, files)?;
        }
    }
    Ok(())
}

fn scan_mtllib(names: &[String], path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    if names.is_empty() {
        return unsupported("OBJ mtllib has no filename", path);
    }
    // OBJ's unquoted syntax treats every following token as a library.
    // Quoted names are preserved by tokenize().
    for name in names {
        let mtl = resolve_local_uri(name, path)?.ok_or_else(|| {
            Error::Unsupported("OBJ mtllib cannot be an embedded data URI".into())
        })?;
        // Check the library before reading its metadata. Its textures
        // may use `..` as long as they stay under the OBJ directory.
        let import_dir = canonical_file(path)?
            .parent()
            .expect("canonical file has a parent")
            .to_path_buf();
        require_import_directory(&mtl, &[import_dir])?;
        files.insert(mtl.clone());
        scan_mtl(&mtl, files)?;
    }
    Ok(())
}

fn scan_mtl(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let bytes = read_metadata(path)?;
    let text = str::from_utf8(&bytes).map_err(|_| {
        Error::Unsupported(format!("MTL metadata is not UTF-8: {}", path.display()))
    })?;
    for line in logical_lines(text) {
        // Only texture statements name files; `newmtl` and other names are not tokenized.
        if !is_mtl_texture_statement(first_word(&line)) {
            continue;
        }
        let tokens = tokenize(&line)?;
        let filename = mtl_texture_filename(&tokens[1..], path)?;
        let dependencies = resolve_local_uris(filename, path)?;
        if dependencies.is_empty() {
            return Err(Error::Unsupported(
                "MTL texture cannot be an embedded data URI".into(),
            ));
        }
        files.extend(dependencies);
    }
    Ok(())
}

fn first_word(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or_default()
}

fn is_mtl_texture_statement(command: &str) -> bool {
    let command = command.to_ascii_lowercase();
    command.starts_with("map_")
        || matches!(
            command.as_str(),
            "bump" | "map_bump" | "disp" | "decal" | "refl"
        )
}

fn mtl_texture_filename<'a>(tokens: &'a [String], path: &Path) -> Result<&'a str> {
    let mut index = 0;
    while index < tokens.len() {
        let token = &tokens[index];
        if !token.starts_with('-') {
            return Ok(token);
        }
        let args = mtl_option_arg_count(tokens, index, path)?;
        if index + args >= tokens.len() {
            return unsupported("incomplete MTL texture option", path);
        }
        index += args + 1;
    }
    Err(Error::Unsupported(format!(
        "MTL texture command has no filename: {}",
        path.display()
    )))
}

/// Return the argument count for the MTL texture option at `tokens[index]`.
fn mtl_option_arg_count(tokens: &[String], index: usize, path: &Path) -> Result<usize> {
    const ONE_ARG: &[&str] = &[
        "-bm",
        "-boost",
        "-texres",
        "-imfchan",
        "-type",
        "-colorspace",
        "-clamp",
        "-blendu",
        "-blendv",
    ];
    const TWO_ARGS: &[&str] = &["-mm"];
    const VEC3_ARGS: &[&str] = &["-o", "-s", "-t"];
    let token = &tokens[index];
    let option = token.to_ascii_lowercase();
    if ONE_ARG.contains(&option.as_str()) {
        Ok(1)
    } else if TWO_ARGS.contains(&option.as_str()) {
        Ok(2)
    } else if VEC3_ARGS.contains(&option.as_str()) {
        Ok(count_numeric_args(&tokens[index + 1..]))
    } else {
        Err(Error::Unsupported(format!(
            "unknown MTL texture option {token:?} in {}",
            path.display()
        )))
    }
}

/// Count up to three leading tokens that parse as `f64` values (`NaN` and infinities included).
fn count_numeric_args(tokens: &[String]) -> usize {
    tokens
        .iter()
        .take(3)
        .take_while(|value| value.parse::<f64>().is_ok())
        .count()
}

fn logical_lines(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let line = line.trim_end();
        if let Some(prefix) = line.strip_suffix('\\') {
            current.push_str(prefix);
            current.push(' ');
        } else {
            current.push_str(line);
            result.push(mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

#[derive(Default)]
struct TokenizeState {
    current: String,
    quote: Option<char>,
    escaped: bool,
    active: bool,
}

impl TokenizeState {
    /// Append one character to the active token.
    fn push_char(&mut self, character: char) {
        self.current.push(character);
        self.active = true;
    }

    /// Consume one character from a line, returning `false` when an unquoted comment begins.
    fn step(&mut self, character: char, tokens: &mut Vec<String>) -> bool {
        if self.escaped {
            self.push_char(character);
            self.escaped = false;
            return true;
        }
        if character == '\\' && self.quote != Some('\'') {
            self.escaped = true;
            return true;
        }
        if let Some(delimiter) = self.quote {
            if character == delimiter {
                self.quote = None;
            } else {
                self.current.push(character);
            }
            self.active = true;
            return true;
        }
        self.step_unquoted(character, tokens)
    }

    /// Consume one character outside quotes and escapes, returning `false` on `#`.
    fn step_unquoted(&mut self, character: char, tokens: &mut Vec<String>) -> bool {
        match character {
            '"' | '\'' => {
                self.quote = Some(character);
                self.active = true;
                true
            }
            '#' => false,
            _ if character.is_whitespace() => {
                if self.active {
                    tokens.push(mem::take(&mut self.current));
                    self.active = false;
                }
                true
            }
            _ => {
                self.push_char(character);
                true
            }
        }
    }

    /// Validate end-of-line quoting/escaping state and flush any trailing token.
    fn finish(self, mut tokens: Vec<String>) -> Result<Vec<String>> {
        if self.escaped || self.quote.is_some() {
            return Err(Error::Unsupported(
                "unterminated OBJ/MTL quoting or escape".into(),
            ));
        }
        if self.active {
            tokens.push(self.current);
        }
        Ok(tokens)
    }
}

fn tokenize(line: &str) -> Result<Vec<String>> {
    let mut tokens = Vec::new();
    let mut state = TokenizeState::default();
    for character in line.chars() {
        if !state.step(character, &mut tokens) {
            break;
        }
    }
    state.finish(tokens)
}

fn read_metadata(path: &Path) -> Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    if len > MAX_METADATA_BYTES {
        return Err(Error::Unsupported(format!(
            "dependency metadata exceeds {MAX_METADATA_BYTES} bytes: {}",
            path.display()
        )));
    }
    let capacity = usize::try_from(len).map_err(|_| {
        Error::Unsupported("dependency metadata is too large for this platform".into())
    })?;
    let mut bytes = Vec::with_capacity(capacity);
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn unsupported<T>(reason: &str, path: &Path) -> Result<T> {
    Err(Error::Unsupported(format!("{reason}: {}", path.display())))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs as unix_fs;

    use super::*;

    #[test]
    fn usd_package_members_resolve_to_their_enclosing_archive() {
        assert_eq!(
            usd_enclosing_file("/data/pack.usdz[textures/albedo.png]"),
            "/data/pack.usdz"
        );
        assert_eq!(
            usd_enclosing_file("/data/run[1]/x.usdz[geo/mesh.usdc]"),
            "/data/run[1]/x.usdz"
        );
        assert_eq!(
            usd_enclosing_file("/data/run[1]/X.USDZ[a.usdz[b.png]]"),
            "/data/run[1]/X.USDZ"
        );
        assert_eq!(
            usd_enclosing_file("/data/run[1]/x.usda"),
            "/data/run[1]/x.usda"
        );
        assert_eq!(usd_enclosing_file("/data/x.usda[1]"), "/data/x.usda[1]");
        assert_eq!(usd_enclosing_file("/data/x]"), "/data/x]");
        assert_eq!(usd_enclosing_file(r"/data/x.usdz[y\]"), r"/data/x.usdz[y\]");
        assert_eq!(
            usd_enclosing_file(r"/data/x.usdz[a\]b.png]"),
            "/data/x.usdz"
        );
        assert_eq!(
            usd_enclosing_file("/data/run[1]/x.usdz"),
            "/data/run[1]/x.usdz"
        );
    }

    #[test]
    fn gltf_closure_resolves_percent_encoded_and_embedded_references() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let scene = dir.path().join("scene.gltf");
        let buffer = dir.path().join("mesh data.bin");
        let image = dir.path().join("albedo.png");
        fs::write(&buffer, b"buffer").expect("dependency fixture operation");
        fs::write(&image, b"image").expect("dependency fixture operation");
        fs::write(
            &scene,
            br#"{"buffers":[{"uri":"mesh%20data.bin","byteLength":6},{"uri":"data:application/octet-stream;base64,AA==","byteLength":1}],"images":[{"uri":"albedo.png"}]}"#,
        )
        .expect("dependency fixture operation");

        let mut files = BTreeSet::new();
        scan_gltf(&scene, &mut files).expect("dependency fixture operation");
        assert_eq!(
            files,
            BTreeSet::from([
                fs::canonicalize(buffer).expect("dependency fixture operation"),
                fs::canonicalize(image).expect("dependency fixture operation")
            ])
        );
    }

    /// Write a GLB holding only the JSON chunk `json`, padded to four bytes.
    fn write_json_glb(path: &Path, json: &[u8]) {
        let mut json = json.to_vec();
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        let json_len = u32::try_from(json.len()).expect("small JSON fixture length fits u32");
        let mut glb = Vec::new();
        glb.extend_from_slice(&0x4654_6c67_u32.to_le_bytes());
        glb.extend_from_slice(&2_u32.to_le_bytes());
        glb.extend_from_slice(&(20 + json_len).to_le_bytes());
        glb.extend_from_slice(&json_len.to_le_bytes());
        glb.extend_from_slice(&0x4e4f_534a_u32.to_le_bytes());
        glb.extend_from_slice(&json);
        fs::write(path, glb).expect("dependency fixture operation");
    }

    #[test]
    fn buffer_without_uri_is_accepted_only_as_a_sized_glb_buffer() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let gltf = dir.path().join("scene.gltf");
        fs::write(&gltf, br#"{"buffers":[{"byteLength":6}]}"#)
            .expect("dependency fixture operation");
        let error = scan_gltf(&gltf, &mut BTreeSet::new())
            .expect_err("a text glTF buffer needs a URI")
            .to_string();
        assert!(
            error.contains("only valid in GLB"),
            "unexpected glTF error: {error}"
        );

        let glb = dir.path().join("scene.glb");
        write_json_glb(&glb, br#"{"buffers":[{"byteLength":6}]}"#);
        let mut files = BTreeSet::new();
        scan_glb(&glb, &mut files).expect("a sized GLB buffer without URI is the binary chunk");
        assert!(files.is_empty(), "the binary chunk is no external file");

        write_json_glb(&glb, br#"{"buffers":[{}]}"#);
        let error = scan_glb(&glb, &mut BTreeSet::new())
            .expect_err("a GLB buffer without URI needs a byte length")
            .to_string();
        assert!(
            error.contains("no byteLength"),
            "unexpected GLB error: {error}"
        );
    }

    #[test]
    fn glb_json_chunk_finds_external_assets_and_checks_bounds() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let path = dir.path().join("scene.glb");
        fs::write(dir.path().join("mesh.bin"), b"buffer").expect("dependency fixture operation");
        let mut json = br#"{"buffers":[{"uri":"mesh.bin","byteLength":6}] }"#.to_vec();
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        let json_len = u64::try_from(json.len()).expect("small JSON fixture length fits u64");
        let total_len = u32::try_from(GLB_HEADER_BYTES + GLB_CHUNK_HEADER_BYTES + json_len)
            .expect("small GLB fixture length fits u32");
        let mut glb = Vec::new();
        glb.extend_from_slice(&0x4654_6c67_u32.to_le_bytes());
        glb.extend_from_slice(&2_u32.to_le_bytes());
        glb.extend_from_slice(&total_len.to_le_bytes());
        glb.extend_from_slice(
            &u32::try_from(json.len())
                .expect("small JSON fixture length fits u32")
                .to_le_bytes(),
        );
        glb.extend_from_slice(&0x4e4f_534a_u32.to_le_bytes());
        glb.extend_from_slice(&json);
        fs::write(&path, glb).expect("dependency fixture operation");

        let mut files = BTreeSet::new();
        scan_glb(&path, &mut files).expect("dependency fixture operation");
        assert_eq!(
            files,
            BTreeSet::from([fs::canonicalize(dir.path().join("mesh.bin"))
                .expect("dependency fixture operation")])
        );

        fs::write(&path, [0_u8; 12]).expect("dependency fixture operation");
        assert!(scan_glb(&path, &mut BTreeSet::new()).is_err());
    }

    #[test]
    fn obj_mtl_closure_handles_library_names_texture_options_and_escaped_names() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        let mtl = dir.path().join("materials lib.mtl");
        let texture = dir.path().join("texture map.png");
        fs::write(&texture, b"image").expect("dependency fixture operation");
        fs::write(&mtl, "newmtl sample\nmap_Kd -o 0 0 0 texture\\ map.png\n")
            .expect("dependency fixture operation");
        fs::write(&obj, "mtllib materials\\ lib.mtl\n").expect("dependency fixture operation");

        let mut files = BTreeSet::new();
        scan_obj(&obj, &mut files).expect("dependency fixture operation");
        assert_eq!(
            files,
            BTreeSet::from([
                fs::canonicalize(mtl).expect("dependency fixture operation"),
                fs::canonicalize(texture).expect("dependency fixture operation")
            ])
        );
    }

    #[test]
    fn obj_call_directives_and_empty_mtllib_fail_closed() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        for (text, expected) in [
            ("v 0 0 0\nCALL other.obj\n", "call directives"),
            ("mtllib\n", "mtllib has no filename"),
        ] {
            fs::write(&obj, text).expect("dependency fixture operation");
            let error = scan_obj(&obj, &mut BTreeSet::new()).expect_err(text);
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains(expected)),
                "{text:?}: {error}"
            );
        }
    }

    #[test]
    fn obj_names_with_quotes_or_backslashes_do_not_block_discovery() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        let mtl = dir.path().join("lib.mtl");
        fs::write(&mtl, "newmtl Bob's \"paint\"\n").expect("dependency fixture operation");
        fs::write(
            &obj,
            "# Bob's chair\no Bob's_chair\ng seat\\back\nmtllib lib.mtl\nusemtl Bob's\nv 0 0 0\n",
        )
        .expect("dependency fixture operation");

        let mut files = BTreeSet::new();
        scan_obj(&obj, &mut files).expect("names on non-file directives are not parsed");
        assert_eq!(
            files,
            BTreeSet::from([fs::canonicalize(mtl).expect("dependency fixture operation")])
        );
    }

    #[test]
    fn dependency_uris_fail_closed_for_remote_malformed_and_missing_files() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let owner = dir.path().join("scene.gltf");
        fs::write(&owner, b"{}").expect("dependency fixture operation");
        for uri in [
            "https://example.invalid/mesh.bin",
            "bad%2",
            "missing.bin",
            "",
            "image.png?query",
            "image.png#fragment",
            "/etc/passwd",
            "\\outside.png",
            "%2Fetc%2Fpasswd",
            "%5Coutside.png",
            "file%3A/etc/passwd",
            "C%3A/outside.png",
        ] {
            assert!(
                matches!(resolve_local_uri(uri, &owner), Err(Error::Unsupported(_))),
                "accepted URI {uri}"
            );
        }
        assert_eq!(
            resolve_local_uri("data:image/png;base64,AA==", &owner)
                .expect("dependency fixture operation"),
            None
        );
        for uri in [
            "/absolute.png",
            "\\absolute.png",
            "%2Fabsolute.png",
            "%5Cabsolute.png",
            "file%3A/absolute.png",
            "C%3A/absolute.png",
        ] {
            assert!(
                matches!(resolve_local_uri(uri, &owner), Err(Error::Unsupported(ref message))
                if message.contains("must be a relative local file reference")),
                "URI must be rejected before filesystem lookup: {uri}"
            );
        }
    }

    #[test]
    fn import_sidecars_reject_parent_escapes_and_allow_normalized_local_paths() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir_all(import_dir.join("sub")).expect("create import subdirectory");
        let outside = dir.path().join("outside.png");
        let texture = import_dir.join("tex.png");
        fs::write(&outside, b"outside").expect("outside texture");
        fs::write(&texture, b"inside").expect("inside texture");
        let scene = import_dir.join("scene.gltf");
        for uri in ["../outside.png", "%2E%2E%2Foutside.png"] {
            fs::write(
                &scene,
                serde_json::json!({"images": [{"uri": uri}]}).to_string(),
            )
            .expect("write escaping glTF");
            let error = scan_import_sidecars(&scene).expect_err("reject parent escape");
            assert!(matches!(error, Error::Unsupported(ref message)
                if message.contains("outside.png") && message.contains(&import_dir.display().to_string())));
        }
        fs::write(&scene, br#"{"images":[{"uri":"sub/../tex.png"}]}"#).expect("write local glTF");
        assert_eq!(
            scan_import_sidecars(&scene).expect("allow normalized local texture"),
            BTreeSet::from([canonical_file(&texture).expect("canonical texture")])
        );

        let obj = import_dir.join("mesh.obj");
        let mtl = import_dir.join("sub/material.mtl");
        fs::write(&obj, "mtllib sub/material.mtl\n").expect("write OBJ");
        fs::write(&mtl, "newmtl local\nmap_Kd ../tex.png\n").expect("write local MTL");
        assert_eq!(
            scan_import_sidecars(&obj).expect("allow texture under OBJ directory"),
            BTreeSet::from([
                canonical_file(&mtl).expect("canonical MTL"),
                canonical_file(&texture).expect("canonical texture"),
            ])
        );
        fs::write(&mtl, "map_Kd ../../outside.png\n").expect("write escaping MTL");
        assert!(matches!(
            scan_import_sidecars(&obj),
            Err(Error::Unsupported(_))
        ));

        // Invalid external metadata must be rejected by path before it is read.
        fs::write(dir.path().join("outside.mtl"), [0xff]).expect("write external MTL");
        fs::write(&obj, "mtllib ../outside.mtl\n").expect("write escaping OBJ");
        assert!(
            matches!(scan_import_sidecars(&obj), Err(Error::Unsupported(ref message))
            if message.contains("outside allowed import directories"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn import_sidecars_reject_symlinks_to_outside_files() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir(&import_dir).expect("create import directory");
        let outside = dir.path().join("outside.png");
        fs::write(&outside, b"outside").expect("write outside texture");
        unix_fs::symlink(&outside, import_dir.join("tex.png")).expect("create texture symlink");
        let scene = import_dir.join("scene.gltf");
        fs::write(&scene, br#"{"images":[{"uri":"tex.png"}]}"#).expect("write glTF");
        assert!(
            matches!(scan_import_sidecars(&scene), Err(Error::Unsupported(ref message))
            if message.contains("outside.png"))
        );
    }

    #[test]
    fn udim_expansion_includes_only_existing_four_digit_tiles() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let first = dir.path().join("albedo.1001.png");
        let second = dir.path().join("albedo.1002.png");
        fs::write(&first, b"a").expect("dependency fixture operation");
        fs::write(&second, b"b").expect("dependency fixture operation");
        // UDIM tiles are 1001 + u + 10 v for u in 0..10 and v in 0..100, so 2000 is the last.
        let last = dir.path().join("albedo.2000.png");
        fs::write(&last, b"c").expect("dependency fixture operation");
        for ignored in ["albedo.1000.png", "albedo.2001.png"] {
            fs::write(dir.path().join(ignored), b"ignored").expect("dependency fixture operation");
        }
        fs::write(dir.path().join("albedo.999.png"), b"ignored")
            .expect("dependency fixture operation");
        fs::write(dir.path().join("albedo.1001.exr"), b"ignored")
            .expect("dependency fixture operation");
        let found = expand_udim(
            dir.path()
                .join("albedo.<UDIM>.png")
                .to_str()
                .expect("dependency fixture operation"),
        )
        .expect("dependency fixture operation");
        assert_eq!(
            found,
            [
                fs::canonicalize(first).expect("dependency fixture operation"),
                fs::canonicalize(second).expect("dependency fixture operation"),
                fs::canonicalize(last).expect("dependency fixture operation")
            ]
        );
        assert!(
            expand_udim(
                dir.path()
                    .join("missing.<UDIM>.png")
                    .to_str()
                    .expect("dependency fixture operation")
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires pinned Blender 5.2.2 runtime with usd-core 26.11"]
    fn usd_dependency_closure_covers_usda_usdc_and_usdz() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = dir.path().join("root.usda");
        let child = dir.path().join("child.usda");
        let texture = dir.path().join("texture.tx");
        let binary = dir.path().join("binary.usdc");
        let package_root = dir.path().join("package_root.usda");
        let package = dir.path().join("scene.usdz");
        fs::write(&texture, b"texture").expect("dependency fixture operation");
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        session
            .with_python(|access| {
                let py = access.raw_python();
                let globals = PyDict::new(py);
                globals.set_item("root", root.to_string_lossy().as_ref())?;
                globals.set_item("child", child.to_string_lossy().as_ref())?;
                globals.set_item("texture", texture.to_string_lossy().as_ref())?;
                globals.set_item("binary", binary.to_string_lossy().as_ref())?;
                globals.set_item("package_root", package_root.to_string_lossy().as_ref())?;
                globals.set_item("package", package.to_string_lossy().as_ref())?;
                py.import("builtins")?.call_method1(
                    "exec",
                    (
                        concat!("from pxr import Usd, Sdf, UsdUtils\n", "child_stage = Usd.Stage.CreateNew(child)\n", "child_stage.GetRootLayer().Save()\n", "stage = Usd.Stage.CreateNew(root)\n", "prim = stage.DefinePrim('/Root', 'Xform')\n", "prim.CreateAttribute('externalAsset', Sdf.ValueTypeNames.Asset).Set(Sdf.AssetPath(texture))\n", "stage.GetRootLayer().subLayerPaths.append(child)\n", "stage.GetRootLayer().Save()\n", "binary_stage = Usd.Stage.CreateNew(binary)\n", "binary_stage.DefinePrim('/Binary', 'Xform')\n", "binary_stage.GetRootLayer().Save()\n", "package_stage = Usd.Stage.CreateNew(package_root)\n", "package_stage.GetRootLayer().subLayerPaths.append(child)\n", "package_stage.GetRootLayer().Save()\n", "assert UsdUtils.CreateNewUsdzPackage(package_root, package)\n"),
                        globals,
                    ),
                )?;
                Ok(())
            })
            .expect("author USD fixtures inside Blender Python");

        let mut usda_files = BTreeSet::new();
        scan_usd(&session, &root, &mut usda_files).expect("dependency fixture operation");
        assert!(
            usda_files.contains(&fs::canonicalize(&root).expect("dependency fixture operation"))
        );
        assert!(
            usda_files.contains(&fs::canonicalize(&child).expect("dependency fixture operation"))
        );
        assert!(
            usda_files.contains(&fs::canonicalize(&texture).expect("dependency fixture operation"))
        );
        let mut binary_files = BTreeSet::new();
        scan_usd(&session, &binary, &mut binary_files).expect("dependency fixture operation");
        assert_eq!(
            binary_files,
            BTreeSet::from([fs::canonicalize(binary).expect("dependency fixture operation")])
        );
        let mut package_files = BTreeSet::new();
        scan_usd(&session, &package, &mut package_files).expect("dependency fixture operation");
        assert_eq!(
            package_files,
            BTreeSet::from([fs::canonicalize(package).expect("dependency fixture operation")])
        );
    }

    #[test]
    #[ignore = "requires pinned Blender 5.2.2 runtime"]
    fn nested_blend_scanner_rejects_escaping_library_without_linking_it() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir(&import_dir).expect("dependency fixture operation");
        let outside = dir.path().join("outside.blend");
        let root = import_dir.join("root.blend");
        let texture = dir.path().join("texture.png");
        fs::write(&texture, b"image").expect("dependency fixture operation");
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        let outside_linked = |session: &BlenderSession| {
            session
                .with_python(|access| {
                    let py = access.raw_python();
                    let globals = PyDict::new(py);
                    py.import("builtins")?.call_method1(
                        "exec",
                        (
                            concat!("import bpy, os\n", "linked = any(os.path.basename(library.filepath) == 'outside.blend'\n", "             for library in bpy.data.libraries)\n"),
                            globals.clone(),
                        ),
                    )?;
                    Ok(globals
                        .get_item("linked")?
                        .expect("scanner probe result")
                        .extract::<bool>()?)
                })
                .expect("inspect linked libraries")
        };
        session
            .with_python(|access| {
                let py = access.raw_python();
                let globals = PyDict::new(py);
                globals.set_item("outside", outside.to_string_lossy().as_ref())?;
                globals.set_item("root", root.to_string_lossy().as_ref())?;
                globals.set_item("texture", texture.to_string_lossy().as_ref())?;
                py.import("builtins")?.call_method1(
                    "exec",
                    (
                        concat!(
                            "import bpy\n",
                            "image = bpy.data.images.load(texture)\n",
                            "bpy.data.libraries.write(outside, {image}, fake_user=True)\n",
                            "with bpy.data.libraries.load(outside, link=True) as (src, dst):\n",
                            "    dst.images = [src.images[0]]\n",
                            "material = bpy.data.materials.new('EscapingLibraryUser')\n",
                            "material.use_nodes = True\n",
                            "material.use_fake_user = True\n",
                            "texture_node = material.node_tree.nodes.new('ShaderNodeTexImage')\n",
                            "texture_node.image = dst.images[0]\n",
                            "bpy.ops.wm.save_as_mainfile(filepath=root)\n"
                        ),
                        globals,
                    ),
                )?;
                Ok(())
            })
            .expect("author escaping Blender fixtures inside Blender Python");
        let _empty = BlendProject::empty(&session).expect("clear fixture project");
        assert!(
            !outside_linked(&session),
            "fixture project must start clean"
        );
        let allowed = [fs::canonicalize(&import_dir).expect("dependency fixture operation")];
        let error =
            discover_nested_blend_paths(&session, &BTreeSet::from([root.clone()]), Some(&allowed))
                .expect_err("escaping nested library must be rejected");
        assert!(
            error
                .to_string()
                .contains("outside allowed import directories"),
            "unexpected error: {error}"
        );
        assert!(
            !outside_linked(&session),
            "the escaping library must be rejected without being linked"
        );
        let parent = [fs::canonicalize(dir.path()).expect("dependency fixture operation")];
        let found = discover_nested_blend_paths(&session, &BTreeSet::from([root]), Some(&parent))
            .expect("a library inside the allowed directory is accepted")
            .into_iter()
            .map(|path| canonical_file(&path).expect("dependency fixture operation"))
            .collect::<BTreeSet<_>>();
        assert!(
            found.contains(&fs::canonicalize(&outside).expect("dependency fixture operation")),
            "found: {found:?}"
        );
    }

    #[test]
    #[ignore = "requires pinned Blender 5.2.2 runtime"]
    fn nested_blend_closure_follows_linked_libraries_and_external_images() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let nested = dir.path().join("nested.blend");
        let root = dir.path().join("root.blend");
        let texture = dir.path().join("texture.png");
        fs::write(&texture, b"image").expect("dependency fixture operation");
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        session
            .with_python(|access| {
                let py = access.raw_python();
                let globals = PyDict::new(py);
                globals.set_item("nested", nested.to_string_lossy().as_ref())?;
                globals.set_item("root", root.to_string_lossy().as_ref())?;
                globals.set_item("texture", texture.to_string_lossy().as_ref())?;
                py.import("builtins")?.call_method1(
                    "exec",
                    (
                        concat!(
                            "import bpy\n",
                            "image = bpy.data.images.load(texture)\n",
                            "bpy.data.libraries.write(nested, {image}, fake_user=True)\n",
                            "with bpy.data.libraries.load(nested, link=True) as (src, dst):\n",
                            "    dst.images = [src.images[0]]\n",
                            "material = bpy.data.materials.new('NestedLibraryUser')\n",
                            "material.use_nodes = True\n",
                            "material.use_fake_user = True\n",
                            "texture_node = material.node_tree.nodes.new('ShaderNodeTexImage')\n",
                            "texture_node.image = dst.images[0]\n",
                            "bpy.ops.wm.save_as_mainfile(filepath=root)\n"
                        ),
                        globals,
                    ),
                )?;
                Ok(())
            })
            .expect("author nested Blender fixtures inside Blender Python");
        let _empty = BlendProject::empty(&session).expect("clear fixture project");
        let found = discover_nested_blend_paths(&session, &BTreeSet::from([root]), None)
            .expect("dependency fixture operation");
        let found = found
            .into_iter()
            .map(|path| canonical_file(&path).expect("dependency fixture operation"))
            .collect::<BTreeSet<_>>();
        assert!(
            found.contains(&fs::canonicalize(nested).expect("dependency fixture operation")),
            "found: {found:?}"
        );
        assert!(
            found.contains(&fs::canonicalize(texture).expect("dependency fixture operation")),
            "found: {found:?}"
        );
    }
}
