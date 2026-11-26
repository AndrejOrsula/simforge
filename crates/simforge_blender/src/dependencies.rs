//! Finds every file that can affect a Blender import.
//!
//! Parsers reject supported sidecar escapes before Blender imports each source to find dependencies
//! such as images and caches.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::{fmt, mem, result, slice, str};

use crate::blender_generator;
use crate::resources::{self, BlenderOperations, MaterialSource, ModifierSpec};
use blr::error::BlError;
use blr::pyo3::exceptions::{PyRuntimeError, PyValueError};
use blr::pyo3::prelude::*;
use blr::pyo3::types::{PyCFunction, PyDict, PyTuple};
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
/// Blender's `FILE_MAX` and `FILE_MAXDIR`: it cuts a longer path or directory part short.
const BLENDER_PATH_BYTES: usize = 1024;
const BLENDER_DIRECTORY_BYTES: usize = 768;
/// Name endings for which Blender loads an image as a movie. Movie container formats can name
/// further files, so such a reference is rejected.
const MOVIE_EXTENSIONS: &[&str] = &[
    ".avi", ".flc", ".mov", ".movie", ".mp4", ".m4v", ".m2v", ".m2t", ".m2ts", ".mts", ".ts",
    ".mv", ".avs", ".wmv", ".ogv", ".ogg", ".r3d", ".dv", ".mpeg", ".mpg", ".mpg2", ".vob", ".mkv",
    ".flv", ".divx", ".xvid", ".mxf", ".webm", ".gif",
];
const USD_EXTENSIONS: &[&str] = &["usd", "usda", "usdc", "usdz"];
const NO_SIDECAR_EXTENSIONS: &[&str] = &["usd", "usda", "usdc", "usdz", "abc", "fbx", "ply", "stl"];

#[derive(Default)]
struct OperationResources {
    declared_paths: BTreeSet<PathBuf>,
    main_paths: BTreeSet<PathBuf>,
    groups: BTreeSet<(PathBuf, String)>,
    materials: BTreeSet<(PathBuf, String)>,
}

/// Return canonical regular files affecting a recipe: bounded glTF and OBJ/MTL parsers find
/// sidecars; Blender and `OpenUSD` find transitive dependencies.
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
    let main = canonical_import(main)?;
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
    let mut paths = discover_blender_paths(session, &BTreeSet::new())?;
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
        collect_verified_import_paths(session, imports, &import_dirs, files)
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
    imports: &BTreeSet<PathBuf>,
    import_dirs: &[PathBuf],
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let mut paths = discover_blender_paths(session, imports)?;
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

/// Why a cache file that is not an Alembic archive is rejected.
const STAGE_CACHE_FILE: &str =
    "Blender reads this cache file as a USD stage, which loads files that its path does not name";

/// A datablock's file reference as Blender stores it.
struct DatablockFile {
    /// The stored path, which may start with `//` or hold backslashes.
    raw: String,
    /// The stored path of the library that holds the datablock, if one does.
    library: Option<String>,
    /// Whether the datablock is an image, whose path may name UDIM tiles.
    image: bool,
    /// Whether the datablock is a cache file that Blender would read as a USD stage.
    stage: bool,
    /// Whether the datablock is an image that Blender reads from the files packed into it.
    /// Its glTF exporter can still read the files that the path names.
    packed: bool,
}

/// What the open project stores about external files.
struct ProjectFiles {
    /// The path of the open blend file, empty when it was never saved.
    main: String,
    /// The file references of its datablocks.
    files: Vec<DatablockFile>,
    /// Every path that Blender itself lists for the project, resolved.
    listed: Vec<String>,
    /// Whether the project has a tiled image, with or without a path.
    tiled: bool,
}

/// The files that the datablocks of the open project name. Blender loads the layers a USD
/// stage refers to, so a cache file it reads as one must be among `stages`, the imports
/// whose layers were scanned.
fn discover_blender_paths(
    session: &BlenderSession,
    stages: &BTreeSet<PathBuf>,
) -> Result<Vec<PathBuf>> {
    let project = session
        .run(|access| collect_bpy_files(access.raw_python()))
        .map_err(backend)?;
    project_paths(&project, stages)
}

/// The files that `project` names, as `discover_blender_paths` returns them.
fn project_paths(project: &ProjectFiles, stages: &BTreeSet<PathBuf>) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for file in &project.files {
        let library = file.library.as_deref();
        if file.packed {
            // Blender reads no file for a packed image. Its glTF exporter loads every image
            // of a material that has a tiled one from its path, so in a project with a
            // tiled image the files that exist are listed. A path that Blender would
            // misread names none: `check_exported_image` rejects what the exporter finds.
            if project.tiled
                && let Ok(path) = image_path(&file.raw, library, &project.main)
            {
                paths.extend(expand_udim(&path, false)?);
            }
            continue;
        }
        let path = stored_path(&file.raw, library, &project.main)?;
        if file.image {
            paths.extend(expand_udim(&path, true)?);
        } else {
            let path = canonical_file(Path::new(&path))?;
            if file.stage && !stages.contains(&path) {
                return unsupported(STAGE_CACHE_FILE, &path);
            }
            paths.push(path);
        }
    }
    // A listed path that exists and that no datablock above names is read in a way this scan
    // does not follow, as the cache of a modifier is. Nothing is read from one that does not
    // exist, such as an unused cache directory.
    let followed = paths.iter().collect::<BTreeSet<_>>();
    for listed in &project.listed {
        if fs::canonicalize(listed).is_ok_and(|path| !followed.contains(&path)) {
            return unsupported(
                "Blender stores a path that the dependency scan does not follow",
                Path::new(listed),
            );
        }
    }
    Ok(paths)
}

/// The path Blender opens for the datablock path `raw` stored in the blend file `base`. It
/// reads a leading `//` as the directory of that file, then `\` as `/`, and resolves `.` and
/// `..` by name. A path it would rewrite further or cut short is an error.
fn datablock_path(raw: &str, base: &str) -> Result<String> {
    let bytes = raw.as_bytes();
    // Blender maps a drive letter to a directory and keeps a leading `\\`.
    let drive = bytes.len() > 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\');
    let mut path = raw.replace('\\', "/");
    // Blender looks for the `//` before it converts backslashes, so `/\` is not that mark.
    if raw.starts_with("//") {
        let base = base.replace('\\', "/");
        let directory = base.rfind('/').map_or("", |slash| &base[..=slash]);
        path = format!("{directory}{}", &path[2..]);
    }
    if drive || raw.starts_with("\\\\") || path.len() >= BLENDER_PATH_BYTES {
        return Err(Error::Unsupported(format!(
            "Blender dependency path is not a path it opens as written: {raw:?}"
        )));
    }
    // Built from a string, so the conversion back loses nothing.
    Ok(lexical_path(Path::new(&path))
        .to_string_lossy()
        .into_owned())
}

/// The path Blender opens for the path `raw` of a datablock in a project whose blend file
/// is `main`. A datablock of a library reads `//` as the directory of that library, whose
/// stored path is `library`.
fn stored_path(raw: &str, library: Option<&str>, main: &str) -> Result<String> {
    match library {
        Some(library) => datablock_path(raw, &datablock_path(library, main)?),
        None => datablock_path(raw, main),
    }
}

/// `stored_path` for an image, by which the scan lists its files. A path whose tiles
/// Blender would look for under other names, or that names no tile file, is an error.
fn image_path(raw: &str, library: Option<&str>, main: &str) -> Result<String> {
    check_tile_tokens(raw)?;
    let path = stored_path(raw, library, main)?;
    check_tile_tokens(&path)?;
    if path.contains("<UDIM>") {
        parse_udim_template(&path)?;
    }
    Ok(path)
}

/// Reject a name Blender reads as a movie.
fn reject_movie(name: &str) -> Result<()> {
    let bytes = name.as_bytes();
    let movie = MOVIE_EXTENSIONS.iter().any(|extension| {
        bytes
            .len()
            .checked_sub(extension.len())
            .is_some_and(|start| bytes[start..].eq_ignore_ascii_case(extension.as_bytes()))
    });
    if movie {
        return Err(Error::Unsupported(format!(
            "movie files are not supported as Blender dependencies: {name}"
        )));
    }
    Ok(())
}

/// Collect the stored file references of the datablocks across Blender's data
/// collections, with the paths that Blender lists. A node that reads a file and an object
/// that simulates are errors.
fn collect_bpy_files(py: Python<'_>) -> result::Result<ProjectFiles, BlError> {
    let bpy = py.import("bpy")?;
    let data = bpy.getattr("data")?;
    reject_import_nodes(&data)?;
    reject_simulations(&data)?;
    let mut files = Vec::new();
    for collection in BLENDER_DATA_COLLECTIONS {
        for block in data.getattr(*collection)?.try_iter()? {
            if let Some(file) = datablock_file(collection, &block?)? {
                files.push(file);
            }
        }
    }
    let options = PyDict::new(py);
    options.set_item("absolute", true)?;
    Ok(ProjectFiles {
        main: data.getattr("filepath")?.extract()?,
        tiled: has_tiled_image(&data)?,
        files,
        listed: bpy
            .getattr("utils")?
            .call_method("blend_paths", (), Some(&options))?
            .extract()?,
    })
}

/// Return true if the open project has a tiled image, with or without a path.
fn has_tiled_image(data: &Bound<'_, PyAny>) -> PyResult<bool> {
    for image in data.getattr("images")?.try_iter()? {
        if image?.getattr("source")?.extract::<String>()? == "TILED" {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Reject a Geometry Nodes import node. It reads a file whose path a socket holds and can
/// compute, so that neither a datablock nor a stored path names the file.
fn reject_import_nodes(data: &Bound<'_, PyAny>) -> PyResult<()> {
    for tree in data.getattr("node_groups")?.try_iter()? {
        let tree = tree?;
        for node in tree.getattr("nodes")?.try_iter()? {
            let node = node?;
            let kind = node.getattr("bl_idname")?.extract::<String>()?;
            if kind.starts_with("GeometryNodeImport") {
                return Err(PyRuntimeError::new_err(format!(
                    "node {} in node tree {} reads a file by path, which is not supported",
                    node.getattr("name")?.repr()?,
                    tree.getattr("name")?.repr()?
                )));
            }
        }
    }
    Ok(())
}

/// Modifiers that simulate.
const SIMULATION_MODIFIERS: &[&str] = &[
    "CLOTH",
    "SOFT_BODY",
    "FLUID",
    "DYNAMIC_PAINT",
    "PARTICLE_SYSTEM",
];

/// Reject an object that simulates. Blender reads the cache files of a simulation when it
/// evaluates the object and writes the ones that are missing, to a directory that the
/// simulation names, and it does not list every one of them.
fn reject_simulations(data: &Bound<'_, PyAny>) -> PyResult<()> {
    for object in data.getattr("objects")?.try_iter()? {
        let object = object?;
        for modifier in object.getattr("modifiers")?.try_iter()? {
            let kind = modifier?.getattr("type")?.extract::<String>()?;
            if SIMULATION_MODIFIERS.contains(&kind.as_str()) {
                return Err(PyRuntimeError::new_err(format!(
                    "object {} simulates with a {kind} modifier, whose cache files are not \
                     supported",
                    object.getattr("name")?.repr()?
                )));
            }
        }
    }
    Ok(())
}

/// One datablock's external file reference, unless Blender reads no file for it: its path
/// is empty, it is the built-in font, or it is a font or a library that Blender reads from
/// the file packed into it. A packed image is returned, because Blender's glTF exporter
/// can read the files that its path names. An image without a path must still store UDIM
/// tiles: that exporter numbers the tile files of every tiled image of a material after
/// the tiles of the first.
fn datablock_file(collection: &str, block: &Bound<'_, PyAny>) -> PyResult<Option<DatablockFile>> {
    let raw = block.getattr("filepath")?.extract::<String>()?;
    if raw.is_empty() || (collection == "fonts" && raw == "<builtin>") {
        if collection == "images" && !tiles_are_udim(block)? {
            return Err(PyRuntimeError::new_err(format!(
                "Blender image {} has a tile outside 1001 to 2000, which numbers files that \
                 the scan does not look for",
                block.getattr("name")?.repr()?
            )));
        }
        return Ok(None);
    }
    if let Some(kind) = further_reads(collection, block)? {
        return Err(PyRuntimeError::new_err(format!(
            "Blender dependency {raw:?} is {kind}, which can read files that its path does not \
             name"
        )));
    }
    let image = collection == "images";
    let packed = is_packed_datablock(collection, block)?;
    if packed && !image {
        return Ok(None);
    }
    let tiled = image && block.getattr("source")?.extract::<String>()? == "TILED";
    if image && (tiled || !packed) {
        // Blender makes the format string of a tiled image from the path as it is stored.
        // It has no use for the path of a packed image that is not tiled.
        check_tile_tokens(&raw).map_err(|error| PyRuntimeError::new_err(error.to_string()))?;
    }
    let library = if block.hasattr("library")? {
        let library = block.getattr("library")?;
        if library.is_none() {
            None
        } else {
            Some(library.getattr("filepath")?.extract::<String>()?)
        }
    } else {
        None
    };
    // Blender reads an Alembic archive by itself and any other cache file, if at all, as a
    // USD stage.
    let stage = collection == "cache_files" && !raw.to_ascii_lowercase().ends_with(".abc");
    Ok(Some(DatablockFile {
        raw,
        library,
        image,
        stage,
        packed,
    }))
}

/// Return true if Blender reads `block` from the file packed into it and not from its path.
fn is_packed_datablock(collection: &str, block: &Bound<'_, PyAny>) -> PyResult<bool> {
    Ok(match collection {
        // Blender drops the packed files of an image unless there is one for each tile.
        "images" => {
            let packed = block.getattr("packed_files")?.len()?;
            packed > 0 && packed == block.getattr("tiles")?.len()?
        }
        "fonts" | "libraries" => !block.getattr("packed_file")?.is_none(),
        // A volume is read from its path whether or not a file is packed into it.
        _ => false,
    })
}

/// What `block` is when Blender can read files other than the one its path names: a media
/// library follows references inside a movie or a sound, a sequence has one file per frame,
/// a multiview image one per view, and a tile outside the UDIM range a name that the scan
/// does not look for. Packing changes none of this.
fn further_reads(collection: &str, block: &Bound<'_, PyAny>) -> PyResult<Option<&'static str>> {
    let flag = |name: &str| block.getattr(name)?.extract::<bool>();
    Ok(match collection {
        "images" => match block.getattr("source")?.extract::<String>()?.as_str() {
            "MOVIE" => Some("a movie"),
            "SEQUENCE" => Some("an image sequence"),
            _ if flag("is_multiview")? => Some("a multiview image"),
            "TILED" if !tiles_are_udim(block)? => {
                Some("a tiled image with a tile outside 1001 to 2000")
            }
            _ => None,
        },
        "movieclips" => Some("a movie clip"),
        "sounds" => Some("a sound"),
        "volumes" if flag("is_sequence")? => Some("a volume sequence"),
        "cache_files" if flag("is_sequence")? => Some("a cache sequence"),
        "cache_files" if !block.getattr("layers")?.is_empty()? => Some("a cache file with layers"),
        _ => None,
    })
}

/// Return true if every tile that `image` stores has a UDIM number.
fn tiles_are_udim(image: &Bound<'_, PyAny>) -> PyResult<bool> {
    for tile in image.getattr("tiles")?.try_iter()? {
        if !(1001..=2000).contains(&tile?.getattr("number")?.extract::<i64>()?) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What Blender's glTF exporter knows about an image whose file it may read.
struct ExportedImage {
    /// The name of the image datablock.
    name: String,
    /// The stored path, which may start with `//` or hold backslashes.
    raw: String,
    /// The stored path of the library that holds the image, if one does.
    library: Option<String>,
    /// The stored path as `bpy.path.abspath` resolves it, which is the name the exporter
    /// reads.
    exported: String,
    /// The numbers of the tiles that the image stores.
    tiles: Vec<i64>,
    /// Whether Blender reads the image from the files packed into it.
    packed: bool,
}

/// Reject an image that Blender's glTF exporter would read from another file than Blender
/// does. The exporter reads the stored path as Python resolves it: a leading `//` is the
/// directory of the open file, also for the image of a library, and `..` is resolved after
/// symlinks. Blender reads `//` as the directory of the library and resolves `..` by name,
/// and that is the file the dependency scan lists.
pub(crate) fn reject_gltf_exporter_misreads(session: &BlenderSession) -> Result<()> {
    let (main, beside_tiled, images) = session
        .run(|access| collect_exported_images(access.raw_python()))
        .map_err(backend)?;
    images
        .iter()
        .try_for_each(|image| check_exported_image(&main, image, beside_tiled))
}

/// The path of the open blend file, whether the project has a tiled image, and every image
/// with a stored path.
fn collect_exported_images(
    py: Python<'_>,
) -> result::Result<(String, bool, Vec<ExportedImage>), BlError> {
    let bpy = py.import("bpy")?;
    let data = bpy.getattr("data")?;
    let path = bpy.getattr("path")?;
    let mut images = Vec::new();
    for image in data.getattr("images")?.try_iter()? {
        let image = image?;
        let raw = image.getattr("filepath_raw")?.extract::<String>()?;
        if raw.is_empty() {
            continue;
        }
        let mut tiles = Vec::new();
        for tile in image.getattr("tiles")?.try_iter()? {
            tiles.push(tile?.getattr("number")?.extract()?);
        }
        let library = image.getattr("library")?;
        images.push(ExportedImage {
            name: image.getattr("name")?.extract()?,
            exported: path.call_method1("abspath", (&raw,))?.extract()?,
            library: if library.is_none() {
                None
            } else {
                Some(library.getattr("filepath")?.extract()?)
            },
            packed: is_packed_datablock("images", &image)?,
            raw,
            tiles,
        });
    }
    Ok((
        data.getattr("filepath")?.extract()?,
        has_tiled_image(&data)?,
        images,
    ))
}

/// Compare the files that the glTF exporter and Blender read for `image` in a project whose
/// blend file is `main`. The exporter takes a packed image from memory and has Python open
/// the file of any other. When the project has a tiled image, which `beside_tiled` says, it
/// treats the images of that image's material as tiled, packed or not: Python opens their
/// tile files, and Blender loads them from their paths, once for each tile that the
/// exporter asks for. Both are then checked for every name, so a name that only one of
/// them looks for can be rejected for the other. The exporter reads no file that it does
/// not find.
fn check_exported_image(main: &str, image: &ExportedImage, beside_tiled: bool) -> Result<()> {
    if image.packed && !beside_tiled {
        return Ok(());
    }
    let listed = match image_path(&image.raw, image.library.as_deref(), main) {
        Ok(path) => Some(path),
        // Blender reads no file for a packed image, and the scan lists none for this path.
        Err(_) if image.packed => None,
        Err(error) => return Err(error),
    };
    let mut names = vec![(image.exported.clone(), listed.clone())];
    if beside_tiled && image.exported.contains("<UDIM>") {
        // The exporter numbers the tiles of every image of a material after the first tiled
        // one, as `10`, a row digit and a column digit, so it can ask for a tile that this
        // image does not store.
        let numbers = (1001..=1099)
            .chain(image.tiles.iter().copied())
            .collect::<BTreeSet<i64>>();
        for number in numbers {
            let number = number.to_string();
            names.push((
                image.exported.replace("<UDIM>", &number),
                listed.as_ref().map(|path| path.replace("<UDIM>", &number)),
            ));
        }
    }
    for (exported, listed) in names {
        // The scan lists regular files only.
        let listed = listed
            .and_then(|path| fs::canonicalize(path).ok())
            .filter(|path| path.is_file());
        for read in exporter_reads(&exported, main, beside_tiled)? {
            let Ok(found) = fs::canonicalize(read) else {
                continue;
            };
            // Nothing is read from a directory. Blender opens any other kind of file.
            if found.is_dir() {
                continue;
            }
            if beside_tiled {
                // Blender loads a file of such a name as a movie, whatever the image is.
                reject_movie(&exported)?;
            }
            if listed.as_ref() != Some(&found) {
                return Err(Error::Unsupported(format!(
                    "Blender's glTF exporter would read image {:?} from {}, which is not the \
                     file that Blender reads for it",
                    image.name,
                    found.display()
                )));
            }
        }
    }
    Ok(())
}

/// The paths at which Blender's glTF exporter looks for the file `name`. Python opens the
/// name as it is. If the file is also `loaded`, Blender reads the name as it does a stored
/// path, after it has taken a drive letter for a directory under the root; a name that it
/// would rewrite further is an error.
fn exporter_reads(name: &str, main: &str, loaded: bool) -> Result<Vec<PathBuf>> {
    let mut reads = vec![PathBuf::from(name)];
    if loaded {
        let name = match name.as_bytes() {
            [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic() => {
                format!("/{}{}", char::from(drive.to_ascii_lowercase()), &name[2..])
            }
            _ => name.to_owned(),
        };
        reads.push(PathBuf::from(datablock_path(&name, main)?));
    }
    Ok(reads)
}

/// Reject an image that Blender's USD exporter would write outside its textures directory
/// or copy as a symbolic link. It names the file of an image that has no stored path after
/// the datablock, whose name can hold separators, and makes a format string of the name of
/// a tiled one. It copies the file of an image that is not packed.
pub(crate) fn reject_usd_exporter_escapes(session: &BlenderSession) -> Result<()> {
    let (named, (main, _, images)) = session
        .run(|access| {
            let py = access.raw_python();
            let named = named_images(&py.import("bpy")?.getattr("data")?)?;
            Ok((named, collect_exported_images(py)?))
        })
        .map_err(backend)?;
    named
        .iter()
        .try_for_each(|(name, tiled)| check_usd_image_name(name, *tiled))?;
    images
        .iter()
        .try_for_each(|image| check_usd_image_copy(&main, image))
}

/// Reject an image whose file Blender's USD exporter would copy as a symbolic link. It
/// copies the file of an image that is not packed, and each tile file of a tiled one, and
/// makes a new link with the text of an old one. From the textures directory, which for
/// USDZ is in Blender's temporary directory, that text can name another file.
fn check_usd_image_copy(main: &str, image: &ExportedImage) -> Result<()> {
    if image.packed {
        return Ok(());
    }
    let path = image_path(&image.raw, image.library.as_deref(), main)?;
    let mut copies = vec![path.clone()];
    copies.extend(
        image
            .tiles
            .iter()
            .map(|tile| path.replace("<UDIM>", &tile.to_string())),
    );
    for copied in copies {
        if fs::symlink_metadata(&copied).is_ok_and(|metadata| metadata.is_symlink()) {
            return Err(Error::Unsupported(format!(
                "Blender's USD exporter would copy image {:?} as the symbolic link {copied}, \
                 not as a file",
                image.name
            )));
        }
    }
    Ok(())
}

/// The name of every image of the project `data` that the USD exporter would name a file
/// after, and whether the image is tiled: an image without a stored path, or with a packed
/// file that has none.
fn named_images(data: &Bound<'_, PyAny>) -> PyResult<Vec<(String, bool)>> {
    let mut images = Vec::new();
    for image in data.getattr("images")?.try_iter()? {
        let image = image?;
        let mut named = image
            .getattr("filepath_raw")?
            .extract::<String>()?
            .is_empty();
        for packed in image.getattr("packed_files")?.try_iter()? {
            named |= packed?.getattr("filepath")?.extract::<String>()?.is_empty();
        }
        if named {
            images.push((
                image.getattr("name")?.extract()?,
                image.getattr("source")?.extract::<String>()? == "TILED",
            ));
        }
    }
    Ok(images)
}

/// Reject the `name` of an image that the USD exporter would not write as one file in its
/// textures directory. It formats the name of a tiled image as Blender does a tiled path.
fn check_usd_image_name(name: &str, tiled: bool) -> Result<()> {
    let formatted = tiled && (name.contains('%') || check_tile_tokens(name).is_err());
    if name.contains(['/', '\\']) || formatted {
        return Err(Error::Unsupported(format!(
            "Blender's USD exporter would name a file after image {name:?}, which is not a \
             plain file name"
        )));
    }
    Ok(())
}

/// `_simforge_abs(raw, base)` of `NESTED_BLEND_SCANNER`: `datablock_path` for its paths.
fn scanner_abs(
    args: &Bound<'_, PyTuple>,
    _keywords: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let (raw, base) = args.extract::<(String, String)>()?;
    datablock_path(&raw, &base).map_err(|error| PyRuntimeError::new_err(error.to_string()))
}

/// `_simforge_file(collection, block)` of `NESTED_BLEND_SCANNER`: `datablock_file` for its
/// datablocks, as the stored path and the stored path of the library. No layers of a
/// library's USD stage were scanned, so such a cache file is an error. A packed image is
/// left to the scan of the project that links it.
fn scanner_file(
    args: &Bound<'_, PyTuple>,
    _keywords: Option<&Bound<'_, PyDict>>,
) -> PyResult<Option<(String, Option<String>)>> {
    let (collection, block) = args.extract::<(String, Bound<'_, PyAny>)>()?;
    let Some(file) = datablock_file(&collection, &block)? else {
        return Ok(None);
    };
    if file.packed {
        return Ok(None);
    }
    if file.stage {
        return Err(PyRuntimeError::new_err(format!(
            "{STAGE_CACHE_FILE}: {:?}",
            file.raw
        )));
    }
    Ok(Some((file.raw, file.library)))
}

/// Embedded Blender Python that walks nested `.blend` libraries. It reads the
/// `roots`, `allowed_directories`, `max_depth`, `max_files` and `max_bytes` globals, calls
/// `_simforge_abs` and `_simforge_file`, and leaves sorted dependency paths in `outputs`
/// and, for images, in `images`.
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
        return _simforge_abs(raw, _simforge_abs(library, bpy.data.filepath))
    path = _simforge_abs(raw, owner)
    if not os.path.isabs(path):
        path = os.path.normpath(os.path.join(os.path.dirname(owner), path))
    return path

queue = [(path, 0) for path in roots]
visited = set()
outputs = set()
images = set()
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
        # `data_from.libraries` lists the libraries this one uses as
        # `(filepath, is_archive)` tuples, so their paths are checked here
        # before anything is linked, and again below on what was kept.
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
            file = _simforge_file(category, block)
            if file is None:
                continue
            resolved = _simforge_resolve(owner, *file)
            if resolved:
                _simforge_check_path(resolved)
                (images if category == 'images' else outputs).add(resolved)
            if len(outputs) + len(images) > max_files:
                raise RuntimeError('nested Blender dependency file limit exceeded')
outputs = sorted(outputs)
images = sorted(images)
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
    let (files, images) = session
        .run(|access| {
            run_nested_blend_scanner(access.raw_python(), &roots, allowed_directories.as_deref())
        })
        .map_err(backend)?;
    let mut paths = files.into_iter().map(PathBuf::from).collect::<Vec<_>>();
    for image in images {
        paths.extend(expand_udim(&image, true)?);
    }
    Ok(paths)
}

/// Convert path references into owned lossy UTF-8 strings for Python bindings.
fn path_strings<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> Vec<String> {
    paths
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// Execute `NESTED_BLEND_SCANNER` in Blender Python and extract its sorted `outputs` and
/// `images`.
fn run_nested_blend_scanner(
    py: Python<'_>,
    roots: &[String],
    allowed_directories: Option<&[String]>,
) -> result::Result<(Vec<String>, Vec<String>), BlError> {
    let globals = nested_blend_scanner_globals(py, roots, allowed_directories)?;
    py.import("builtins")?
        .call_method1("exec", (NESTED_BLEND_SCANNER, globals.clone()))?;
    let list = |name: &str| -> PyResult<Vec<String>> {
        globals
            .get_item(name)?
            .ok_or_else(|| {
                PyRuntimeError::new_err("nested Blender dependency scanner returned no result")
            })?
            .extract()
    };
    Ok((list("outputs")?, list("images")?))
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
    globals.set_item(
        "_simforge_abs",
        PyCFunction::new_closure(py, None, None, scanner_abs)?,
    )?;
    globals.set_item(
        "_simforge_file",
        PyCFunction::new_closure(py, None, None, scanner_file)?,
    )?;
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
    match session.run(|access| collect_usd_closure(access.raw_python(), root)) {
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

/// The files Blender may read for the image path `raw`: the file of that name and, for a
/// path with a `<UDIM>` token, every existing tile. An importer opens the path as written and
/// looks for tiles when that fails; a datablock reads one or the other, as its source says.
/// One of them must exist when the image is `required`. A tiled path that Blender would read
/// differently is an error.
fn expand_udim(raw: &str, required: bool) -> Result<Vec<PathBuf>> {
    check_tile_tokens(raw)?;
    // What Blender reads must be a file that can be opened. What only its glTF exporter
    // would read counts when it is one.
    let literal = if required {
        fs::symlink_metadata(raw).is_ok()
    } else {
        fs::metadata(raw).is_ok_and(|metadata| metadata.is_file())
    };
    if !raw.contains("<UDIM>") {
        return if required || literal {
            Ok(vec![canonical_file(Path::new(raw))?])
        } else {
            Ok(Vec::new())
        };
    }
    let (parent, prefix, suffix) = parse_udim_template(raw)?;
    let mut results = if required || parent.is_dir() {
        collect_udim_tiles(parent, prefix, suffix)?
    } else {
        Vec::new()
    };
    if literal {
        results.push(canonical_file(Path::new(raw))?);
    }
    if results.is_empty() && required {
        return Err(Error::Unsupported(format!(
            "UDIM image has no file of that name and no existing tiles: {raw}"
        )));
    }
    results.sort();
    results.dedup();
    Ok(results)
}

/// Reject an image path whose tiles Blender would look for under other names than the scan.
/// The path is checked as it is stored and again once it is resolved, because Blender
/// formats the stored path and Cycles replaces the tokens of the resolved one.
fn check_tile_tokens(raw: &str) -> Result<()> {
    if raw.contains("<UVTILE>") {
        return Err(Error::Unsupported(format!(
            "image paths with a <UVTILE> token are not supported: {raw}"
        )));
    }
    let Some((_, rest)) = raw.split_once("<UDIM>") else {
        return Ok(());
    };
    // Blender turns a tiled path into a format string for the tile number.
    if raw.contains('%') {
        return Err(Error::Unsupported(format!(
            "a UDIM image path must not contain `%`: {raw}"
        )));
    }
    // Blender replaces every token with the tile number, in a directory name too.
    if rest.contains("<UDIM>") {
        return Err(Error::Unsupported(format!(
            "multiple UDIM tokens in {raw:?}"
        )));
    }
    // Blender reads the tile number greedily, so a following digit would join it.
    if rest.starts_with(|character: char| character.is_ascii_digit()) {
        return Err(Error::Unsupported(format!(
            "a digit follows the UDIM token in {raw:?}"
        )));
    }
    Ok(())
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
    let canonical = canonical_file(path)?;
    // Blender reads `\` as `/` in the paths it derives from this one.
    if canonical.to_str().is_none_or(|text| text.contains('\\')) {
        return Err(Error::Unsupported(format!(
            "Blender import path must be UTF-8 without a backslash: {}",
            canonical.display()
        )));
    }
    // Its importers keep the path in a fixed buffer and cut a longer one short.
    if canonical.as_os_str().len() >= BLENDER_PATH_BYTES {
        return unsupported("the import path is too long for Blender", &canonical);
    }
    Ok(canonical)
}

/// The canonical path of `path`, which must name a regular file this process can read: when
/// Blender cannot open a file, its importers look for another.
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
    File::open(&canonical).map_err(|error| {
        Error::Unsupported(format!(
            "cannot read Blender input dependency {}: {error}",
            path.display()
        ))
    })?;
    Ok(canonical)
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// What a reference names, which decides how Blender opens it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reference {
    /// A file opened under the name as written.
    File,
    /// An image, which can be a set of UDIM tiles and must not be a movie.
    Image,
}

/// The files the glTF `uri` in `owner` names. The directory of `owner` is the import
/// directory.
fn resolve_local_uris(uri: &str, owner: &Path, kind: Reference) -> Result<Vec<PathBuf>> {
    if uri.starts_with("data:") {
        // Blender's glTF importer decodes only a base64 payload and opens every other
        // `data:` URI as a path.
        if uri.contains(";base64,") {
            return Ok(Vec::new());
        }
        return Err(Error::Unsupported(
            "data URI without a base64 payload is not an embedded file".into(),
        ));
    }
    // That importer reads `\` as `/` before it decodes percent escapes.
    let uri = &uri.replace('\\', "/");
    if uri.is_empty() || uri.contains('?') || uri.contains('#') || has_uri_scheme(uri) {
        return Err(Error::Unsupported(format!(
            "external URI is not a supported local file reference: {uri:?}"
        )));
    }
    let decoded = percent_decode(uri)?;
    // An escaped `\` is still one after that step, and Blender's image loader reads it as `/`.
    if decoded.contains('\\') {
        return Err(Error::Unsupported(format!(
            "dependency URI must not encode a backslash: {uri:?}"
        )));
    }
    let import_dir = owner.parent().unwrap_or_else(|| Path::new("."));
    resolve_reference(&decoded, owner, uri, import_dir, kind)
}

/// The files the relative `reference` names from the directory of `owner`, resolved by name
/// as Blender does. `/` is its only separator, and `shown` is how its file spells it. A
/// reference that leaves `import_dir` by name fails before any file is looked up.
fn resolve_reference(
    reference: &str,
    owner: &Path,
    shown: &str,
    import_dir: &Path,
    kind: Reference,
) -> Result<Vec<PathBuf>> {
    if has_uri_scheme(reference) || reference.starts_with('/') || !names_a_file(reference) {
        return Err(Error::Unsupported(format!(
            "dependency must be a relative local file reference: {shown:?}"
        )));
    }
    let directory = owner.parent().unwrap_or_else(|| Path::new("."));
    let resolved = blender_path(&directory.join(reference), owner)?;
    require_import_directory(&resolved, slice::from_ref(&import_dir.to_path_buf()))?;
    if kind == Reference::File {
        return Ok(vec![canonical_file(&resolved)?]);
    }
    let Some(resolved) = resolved.to_str() else {
        return unsupported("a referenced image path is not UTF-8", owner);
    };
    reject_movie(resolved)?;
    expand_udim(resolved, true)
}

/// Whether the last part of the `/`-separated `reference` can name a file. Blender opens a
/// name that ends in a separator differently from one that does not.
fn names_a_file(reference: &str) -> bool {
    let last = reference.rsplit('/').next().unwrap_or_default();
    !matches!(last, "" | "." | "..")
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
    // Blender opens a buffer under its name as written and an image through its image loader.
    for (section, kind) in [("buffers", Reference::File), ("images", Reference::Image)] {
        let mut uris = Vec::new();
        collect_gltf_section_uris(value, section, path, is_glb, &mut uris)?;
        for uri in uris {
            files.extend(resolve_local_uris(uri, path, kind)?);
        }
    }
    Ok(())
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

/// Add the material libraries and textures of the OBJ file at the canonical `path`.
fn scan_obj(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let bytes = read_metadata(path)?;
    let text = str::from_utf8(&bytes).map_err(|_| {
        Error::Unsupported(format!("OBJ metadata is not UTF-8: {}", path.display()))
    })?;
    let import_dir = path.parent().unwrap_or_else(|| Path::new("."));
    if path.as_os_str().len() >= BLENDER_PATH_BYTES {
        return unsupported("OBJ path is too long for Blender", path);
    }
    let mut libraries = BTreeSet::new();
    for line in obj_lines(text) {
        // Only `call` and `mtllib` name files, and Blender does not read `call`.
        if first_word(&line).eq_ignore_ascii_case("call") {
            return unsupported("OBJ call directives are not supported", path);
        }
        if let Some(name) = obj_mtllib_name(&line, path)? {
            // Blender splits a library path at `\` as well as at `/`.
            if name.starts_with('/') || name.contains('\\') || !names_a_file(name) {
                return Err(Error::Unsupported(format!(
                    "OBJ mtllib must be a relative path to a file without a backslash: {name:?}"
                )));
            }
            libraries.insert(blender_path(&import_dir.join(name), path)?);
        }
    }
    // Blender also loads a library named after the OBJ file when one exists.
    let default_library = default_mtl_library(path)?;
    if default_library.exists() {
        libraries.insert(blender_path(&default_library, path)?);
    }
    let import_dirs = [import_dir.to_path_buf()];
    for library in libraries {
        // Check the library by name and by target before reading it. Its textures may use
        // `..` as long as they stay under the OBJ directory.
        require_import_directory(&library, &import_dirs)?;
        let mtl = canonical_file(&library)?;
        require_import_directory(&mtl, &import_dirs)?;
        files.insert(mtl);
        scan_mtl(&library, import_dir, files)?;
    }
    Ok(())
}

/// The library Blender loads by default for the OBJ file at `path`: `.mtl` replaces the
/// extension, which starts at the last `.` that follows another character of the file name.
/// A library path that Blender could not hold is an error.
fn default_mtl_library(path: &Path) -> Result<PathBuf> {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return unsupported("OBJ file name is not UTF-8", path);
    };
    let first = name
        .find(|character| character != '.')
        .unwrap_or(name.len());
    let stem = name[first..]
        .rfind('.')
        .map_or(name, |dot| &name[..first + dot]);
    let library = path.with_file_name(format!("{stem}.mtl"));
    // Blender keeps the OBJ path when the library path does not fit its buffer, and would
    // then read the OBJ file as its own material library.
    if library.as_os_str().len() >= BLENDER_PATH_BYTES {
        return unsupported(
            "the OBJ path is too long for Blender to name its material library",
            path,
        );
    }
    Ok(library)
}

/// The path Blender opens for `path`, with `.` and `..` resolved by name. Blender cuts a
/// longer path short, which would name another file, so such a path in `owner` is an error.
fn blender_path(path: &Path, owner: &Path) -> Result<PathBuf> {
    // The directory part, with its separator, has a shorter limit of its own.
    let directory_bytes = path
        .parent()
        .map_or(0, |parent| parent.as_os_str().len() + 1);
    if path.as_os_str().len() >= BLENDER_PATH_BYTES || directory_bytes >= BLENDER_DIRECTORY_BYTES {
        return unsupported("a referenced path is too long for Blender", owner);
    }
    Ok(lexical_path(path))
}

/// `path` with `.` and `..` resolved by name, as Blender does before it opens a path, so that
/// after a symlinked directory `..` names the directory that holds the link.
fn lexical_path(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(normal.components().next_back(), Some(Component::Normal(_))) =>
            {
                normal.pop();
            }
            Component::ParentDir if normal.has_root() => {}
            other => normal.push(other),
        }
    }
    normal
}

/// Whether Blender's OBJ and MTL parsers treat `character` as a blank.
fn is_blank(character: char) -> bool {
    character <= ' '
}

/// Lines as Blender's OBJ importer reads them: a backslash followed only by blanks before
/// the line end joins the next line with a space.
fn obj_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut rest = text;
    while let Some(index) = rest.find(['\n', '\\']) {
        current.push_str(&rest[..index]);
        let after = &rest[index + 1..];
        if rest.as_bytes()[index] == b'\n' {
            lines.push(mem::take(&mut current));
            rest = after;
            continue;
        }
        let blanks = after
            .bytes()
            .take_while(|byte| *byte <= b' ' && *byte != b'\n')
            .count();
        if after.as_bytes().get(blanks) == Some(&b'\n') {
            current.push(' ');
            rest = &after[blanks + 1..];
        } else {
            current.push('\\');
            rest = after;
        }
    }
    current.push_str(rest);
    lines.push(current);
    lines
}

/// The library an OBJ line names for Blender's importer: after `mtllib` and one blank, the
/// whole rest of the line is one name, without surrounding blanks or one pair of quotes.
fn obj_mtllib_name<'line>(line: &'line str, path: &Path) -> Result<Option<&'line str>> {
    let Some(rest) = line.trim_start_matches(is_blank).strip_prefix("mtllib") else {
        return Ok(None);
    };
    // The keyword takes one blank after it; without one, this is another word.
    let mut characters = rest.chars();
    if characters
        .next()
        .is_some_and(|character| !is_blank(character))
    {
        return Ok(None);
    }
    let name = characters.as_str().trim_matches([' ', '\t', '\r', '\n']);
    let name = if name.len() > 2 && name.starts_with('"') && name.ends_with('"') {
        &name[1..name.len() - 1]
    } else {
        name
    };
    if name.is_empty() {
        return unsupported("OBJ mtllib has no filename", path);
    }
    Ok(Some(name))
}

/// Add the textures of the material library at `path`. This is the path Blender opens, so
/// its directory, by name, is where that importer looks for them.
fn scan_mtl(path: &Path, import_dir: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let bytes = read_metadata(path)?;
    let text = str::from_utf8(&bytes).map_err(|_| {
        Error::Unsupported(format!("MTL metadata is not UTF-8: {}", path.display()))
    })?;
    for line in text.split('\n') {
        if let Some(name) = mtl_texture_name(line, path)? {
            // Blender reads `\` as `/` in an image path and does not decode it.
            let reference = name.replace('\\', "/");
            files.extend(resolve_reference(
                &reference,
                path,
                &name,
                import_dir,
                Reference::Image,
            )?);
        }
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

/// The texture options Blender's MTL parser reads; each must be followed by a blank.
const MTL_TEXTURE_OPTIONS: &[&str] = &[
    "-o", "-s", "-bm", "-type", "-blendu", "-blendv", "-boost", "-cc", "-clamp", "-imfchan", "-mm",
    "-t", "-texres",
];

/// The file an MTL line names for Blender's importer, which reads the options it knows and
/// takes the whole rest of the line, without quotes, as one name. A line it would read
/// differently from what its author meant (an option it does not know, or a malformed number
/// before the name) is rejected, so the file declared here is the one Blender opens.
fn mtl_texture_name(line: &str, path: &Path) -> Result<Option<String>> {
    let line = line.trim_start_matches(is_blank);
    let keyword = line.split(is_blank).next().unwrap_or_default();
    if !is_mtl_texture_statement(keyword) {
        return Ok(None);
    }
    let mut rest = &line[keyword.len()..];
    loop {
        rest = rest.trim_start_matches(is_blank);
        let option = MTL_TEXTURE_OPTIONS.iter().find_map(|option| {
            let after = rest.strip_prefix(option)?;
            after.starts_with(is_blank).then_some((*option, after))
        });
        rest = match option {
            Some(("-o" | "-s", after)) => skip_numbers(after, 3, path)?,
            Some(("-bm", after)) => skip_numbers(after, 1, path)?,
            Some(("-mm", after)) => skip_words(after, 2),
            Some(("-t", after)) => skip_words(after, 3),
            Some((_, after)) => skip_words(after, 1),
            None => break,
        };
    }
    let name = rest
        .trim_end_matches([' ', '\t', '\r', '\n'])
        .replace('"', "");
    if name.is_empty() {
        return unsupported("MTL texture command has no filename", path);
    }
    if name.starts_with('-') {
        return Err(Error::Unsupported(format!(
            "unknown MTL texture option {:?} in {}",
            name.split(is_blank).next().unwrap_or_default(),
            path.display()
        )));
    }
    Ok(Some(name))
}

/// Skip `count` blank-separated words, as Blender does for an option it does not use.
fn skip_words(mut rest: &str, count: usize) -> &str {
    for _ in 0..count {
        rest = rest
            .trim_start_matches(is_blank)
            .trim_start_matches(|character| !is_blank(character));
    }
    rest
}

/// Skip up to `count` numbers, as Blender does for an option that takes them: a word that is
/// no number ends them and stays. A word that only starts like a number is rejected: Blender
/// leaves `4k.png` for the name but reads the sign of `+tex.png` and the start of
/// `1e999x.png`, and no texture name needs to look like these.
fn skip_numbers<'line>(mut rest: &'line str, count: usize, path: &Path) -> Result<&'line str> {
    for _ in 0..count {
        let start = rest.trim_start_matches(is_blank);
        let word = start.split(is_blank).next().unwrap_or_default();
        let unsigned = word.strip_prefix('+').unwrap_or(word);
        let unsigned = unsigned.strip_prefix('-').unwrap_or(unsigned);
        if is_number(unsigned) {
            rest = &start[word.len()..];
        } else if word.starts_with('+') || starts_like_number(unsigned) {
            return unsupported("MTL texture option has a malformed number", path);
        } else {
            return Ok(start);
        }
    }
    Ok(rest)
}

/// Whether Blender's float parser reads all of the unsigned `word` as one number.
fn is_number(word: &str) -> bool {
    if ["inf", "infinity", "nan"]
        .iter()
        .any(|name| word.eq_ignore_ascii_case(name))
    {
        return true;
    }
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    let (mantissa, exponent) = match word.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (word, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    digits(whole)
        && digits(fraction)
        && !(whole.is_empty() && fraction.is_empty())
        && exponent.is_none_or(|exponent| {
            let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            !exponent.is_empty() && digits(exponent)
        })
}

/// Whether Blender's float parser reads a number at the start of the unsigned `word`.
fn starts_like_number(word: &str) -> bool {
    let bytes = word.as_bytes();
    let digit = |index: usize| bytes.get(index).is_some_and(u8::is_ascii_digit);
    digit(0)
        || (bytes.first() == Some(&b'.') && digit(1))
        || ["inf", "nan"].iter().any(|name| {
            bytes
                .get(..3)
                .is_some_and(|start| start.eq_ignore_ascii_case(name.as_bytes()))
        })
}

fn read_metadata(path: &Path) -> Result<Vec<u8>> {
    let too_large = || {
        Error::Unsupported(format!(
            "dependency metadata exceeds {MAX_METADATA_BYTES} bytes: {}",
            path.display()
        ))
    };
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_METADATA_BYTES {
        return Err(too_large());
    }
    // The read is bounded too, because the file can grow after its length was taken.
    let mut bytes = Vec::new();
    file.take(MAX_METADATA_BYTES + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_or(true, |length| length > MAX_METADATA_BYTES) {
        return Err(too_large());
    }
    Ok(bytes)
}

fn unsupported<T>(reason: &str, path: &Path) -> Result<T> {
    Err(Error::Unsupported(format!("{reason}: {}", path.display())))
}

#[cfg(test)]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::{self as unix_fs, PermissionsExt};

    use tempfile::TempDir;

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
    fn obj_mtl_closure_reads_names_and_options_as_blender_does() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        let write = |name: &str, text: &str| {
            let path = dir.path().join(name);
            fs::write(&path, text).expect("dependency fixture operation");
            fs::canonicalize(path).expect("dependency fixture operation")
        };
        // The rest of an `mtllib` line is one name, a vertical tab is a blank, one pair of
        // quotes is dropped and a backslash before the line end joins the next line.
        fs::write(
            &obj,
            "mtllib spaced lib.mtl\r\n \x0bmtllib\x0b\"quoted lib.mtl\"\nmtllib joined\\ \t\nlib.mtl\n\
             mtllibs ignored.mtl\nusemtl mtllib\n",
        )
        .expect("dependency fixture operation");
        let expected = BTreeSet::from([
            write(
                "spaced lib.mtl",
                "newmtl a\nmap_Kd -o 0 0 0 texture map.png\r\n",
            ),
            write(
                "quoted lib.mtl",
                "newmtl b\n\tmap_Bump -bm 0.5 \"quoted map.png\"\n",
            ),
            write(
                "joined lib.mtl",
                "newmtl c\nbump -mm 0 1 -type sphere -texres 512 -s 1 2 ./plain.png\n",
            ),
            // Blender also loads the library named after the OBJ file.
            write(
                "mesh.mtl",
                "newmtl d\nmap_Ks -t 1 2 3 -o 1e3 -.5 +2. by\\name.png\n",
            ),
            write("texture map.png", "image"),
            write("quoted map.png", "image"),
            write("plain.png", "image"),
            {
                fs::create_dir(dir.path().join("by")).expect("dependency fixture operation");
                write("by/name.png", "image")
            },
        ]);

        let files = scan_import_sidecars(&obj).expect("dependency fixture operation");
        assert_eq!(files, expected, "the closure holds what Blender opens");
    }

    #[test]
    fn mtl_texture_lines_blender_reads_differently_fail_closed() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir(&import_dir).expect("create import directory");
        fs::write(dir.path().join("outside.png"), b"outside").expect("outside texture");
        for name in ["inside.png", "4k.png", "tex.png", "clip.GIF"] {
            fs::write(import_dir.join(name), b"inside").expect("inside texture");
        }
        let obj = import_dir.join("mesh.obj");
        let mtl = import_dir.join("mesh.mtl");
        fs::write(&obj, "v 0 0 0\n").expect("write OBJ");
        for (line, expected) in [
            // Blender takes the rest of the line as one name, which here leaves the directory.
            (
                "map_Kd inside.png ../../../outside.png",
                "outside allowed import directories",
            ),
            (
                "map_Kd -colorspace sRGB tex.png",
                "unknown MTL texture option",
            ),
            ("map_Kd -o", "unknown MTL texture option"),
            // Blender reads part of some such words as a number, so all of them are rejected.
            ("map_Kd -o 1e999../tex.png", "malformed number"),
            ("map_Kd -o 1 +tex.png", "malformed number"),
            ("map_Kd -s 1 4k.png", "malformed number"),
            ("map_Kd -bm nancy.png", "malformed number"),
            ("map_Kd", "has no filename"),
            ("map_Kd -o 1 2 3 ", "has no filename"),
            ("map_Kd -type sphere", "has no filename"),
            // Blender does not decode percent escapes in a material library.
            ("map_Kd tex%2Epng", "cannot resolve"),
            (
                "map_Kd /etc/hostname",
                "must be a relative local file reference",
            ),
            (
                "map_Kd \\etc\\hostname",
                "must be a relative local file reference",
            ),
            // Blender opens a name that ends in a separator as a directory.
            ("map_Kd tex.png/", "must be a relative local file reference"),
            ("map_Kd sub\\", "must be a relative local file reference"),
            // A name that leaves the directory fails before any file is looked up.
            (
                "map_Kd ../missing/none.png",
                "outside allowed import directories",
            ),
            // Blender reads an image with such an ending through FFmpeg.
            ("map_Kd clip.GIF", "movie files are not supported"),
        ] {
            fs::write(&mtl, format!("newmtl m\n{line}\n")).expect("write MTL");
            let error = scan_import_sidecars(&obj).expect_err(line);
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains(expected)),
                "{line:?}: {error}"
            );
        }
        let long = format!("map_Kd {}tex.png", "sub/../".repeat(160));
        fs::write(&mtl, long).expect("write MTL");
        let error = scan_import_sidecars(&obj).expect_err("overlong texture path");
        assert!(
            matches!(&error, Error::Unsupported(message) if message.contains("too long for Blender")),
            "a path Blender would cut short is rejected: {error}"
        );
    }

    #[test]
    fn obj_call_directives_and_unusable_mtllib_names_fail_closed() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        fs::write(dir.path().join("lib.mtl"), "newmtl m\n").expect("dependency fixture operation");
        for (text, expected) in [
            (
                "v 0 0 0\nCALL other.obj\n",
                "call directives are not supported",
            ),
            ("mtllib\n", "mtllib has no filename"),
            ("mtllib \t\r\n", "mtllib has no filename"),
            ("mtllib /lib.mtl\n", "must be a relative path"),
            // Blender splits a library path at a backslash and opens `lib.mtl/` as a directory.
            ("mtllib sub\\lib.mtl\n", "without a backslash"),
            ("mtllib lib.mtl/\n", "must be a relative path to a file"),
            ("mtllib ..\n", "must be a relative path to a file"),
            // Blender has no comments after a name: the whole rest of the line names the file.
            ("mtllib lib.mtl # comment\n", "cannot resolve"),
            ("mtllib lib.mtl other.mtl\n", "cannot resolve"),
        ] {
            fs::write(&obj, text).expect("dependency fixture operation");
            let error = scan_import_sidecars(&obj).expect_err(text);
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

        assert_eq!(
            scan_import_sidecars(&obj).expect("names on non-file directives are not parsed"),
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
            "DATA:image/png;base64,AA==",
            "sub%5Cimage.png",
        ] {
            assert!(
                matches!(
                    resolve_local_uris(uri, &owner, Reference::Image),
                    Err(Error::Unsupported(_))
                ),
                "accepted URI {uri}"
            );
        }
        assert!(
            resolve_local_uris("data:image/png;base64,AA==", &owner, Reference::Image)
                .expect("dependency fixture operation")
                .is_empty(),
            "a base64 data URI names no file"
        );
        // Blender opens a `data:` URI without a base64 payload as a path.
        fs::write(dir.path().join("data:image.png"), b"image")
            .expect("dependency fixture operation");
        for uri in ["data:image.png", "data:image/png,../outside.png"] {
            assert!(
                matches!(resolve_local_uris(uri, &owner, Reference::Image), Err(Error::Unsupported(ref message))
                if message.contains("without a base64 payload")),
                "data URI without base64 must be rejected: {uri}"
            );
        }
        for uri in [
            "/absolute.png",
            "\\absolute.png",
            "%2Fabsolute.png",
            "file%3A/absolute.png",
            "C%3A/absolute.png",
            // A reference must name a file, not a directory.
            "image.png/",
            "sub/",
            "sub/..",
            ".",
        ] {
            assert!(
                matches!(resolve_local_uris(uri, &owner, Reference::Image), Err(Error::Unsupported(ref message))
                if message.contains("must be a relative local file reference")),
                "URI must be rejected before filesystem lookup: {uri}"
            );
        }
    }

    #[test]
    fn dependency_uris_with_an_escaped_backslash_or_an_overlong_path_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let owner = dir.path().join("scene.gltf");
        fs::create_dir(dir.path().join("sub")).expect("dependency fixture operation");
        fs::write(dir.path().join("image.png"), b"image").expect("dependency fixture operation");
        // Blender's image loader reads the `\` this decodes to as `/`, so the name alone does
        // not say which file it opens.
        for uri in ["sub%5Cimage.png", "sub%5c..%5Cimage.png"] {
            let error = resolve_local_uris(uri, &owner, Reference::Image).expect_err(uri);
            assert!(
                matches!(&error, Error::Unsupported(message)
                    if message.contains("must not encode a backslash")),
                "{uri}: {error}"
            );
        }
        // A raw `\` is a separator for the glTF importer.
        assert_eq!(
            resolve_local_uris("sub\\..\\image.png", &owner, Reference::Image)
                .expect("raw backslashes"),
            [fs::canonicalize(dir.path().join("image.png")).expect("canonical image")]
        );
        // The file exists, but Blender would cut its path short.
        let long = format!("{}image.png", "sub/../".repeat(160));
        let error = resolve_local_uris(&long, &owner, Reference::Image).expect_err("overlong URI");
        assert!(
            matches!(&error, Error::Unsupported(message)
                if message.contains("too long for Blender")),
            "{error}"
        );
    }

    #[test]
    fn blender_path_rejects_what_blender_would_cut_short() {
        let owner = Path::new("/import/mesh.obj");
        let file = |bytes: usize| PathBuf::from(format!("/{}", "f".repeat(bytes - 1)));
        assert!(
            blender_path(&file(BLENDER_PATH_BYTES - 1), owner).is_ok(),
            "a path one byte under the limit fits"
        );
        assert!(
            blender_path(&file(BLENDER_PATH_BYTES), owner).is_err(),
            "a path at the limit leaves no room for the terminator"
        );
        // The directory part counts with its separator.
        let nested = |bytes: usize| PathBuf::from(format!("/{}/f", "d".repeat(bytes - 2)));
        assert!(
            blender_path(&nested(BLENDER_DIRECTORY_BYTES - 1), owner).is_ok(),
            "a directory part one byte under the limit fits"
        );
        assert!(
            blender_path(&nested(BLENDER_DIRECTORY_BYTES), owner).is_err(),
            "a directory part at the limit does not fit"
        );
    }

    #[test]
    fn datablock_paths_resolve_as_blender_opens_them() {
        let base = "/library/asset.blend";
        for (raw, base, expected) in [
            ("/import/tex.png", base, "/import/tex.png"),
            // Blender reads `\` as `/` and resolves `..` by name.
            (
                "/import/textures\\wood.png",
                base,
                "/import/textures/wood.png",
            ),
            ("/import/link/..\\./tex.png", base, "/import/tex.png"),
            (
                "/import/albedo.<UDIM>.png",
                base,
                "/import/albedo.<UDIM>.png",
            ),
            // A leading `//` is the directory of the blend file, whatever follows it.
            ("//tex.png", base, "/library/tex.png"),
            ("//..\\tex.png", base, "/tex.png"),
            ("///tex.png", base, "/library/tex.png"),
            ("//\\tex.png", base, "/library/tex.png"),
            ("//tex.png", "/odd\\name/asset.blend", "/odd/name/tex.png"),
            // Without a saved blend file only the mark is dropped.
            ("//tex.png", "", "tex.png"),
            // `/\` is not that mark: the path is absolute.
            ("/\\outside/tex.png", base, "/outside/tex.png"),
            ("/\\..\\outside/tex.png", base, "/outside/tex.png"),
        ] {
            assert_eq!(datablock_path(raw, base).expect(raw), expected, "{raw}");
        }
        let long = format!("/{}", "f".repeat(BLENDER_PATH_BYTES));
        // Short enough as stored, too long once the directory of the blend file is added.
        let joined = |bytes: usize| format!("//{}", "f".repeat(bytes - "/library/".len()));
        let long_joined = joined(BLENDER_PATH_BYTES);
        for raw in [
            "C:\\textures\\wood.png",
            "c:/textures/wood.png",
            "\\\\server\\share\\wood.png",
            &long,
            &long_joined,
        ] {
            assert!(
                matches!(datablock_path(raw, base), Err(Error::Unsupported(_))),
                "accepted datablock path {raw}"
            );
        }
        assert!(
            datablock_path(&long_joined, "").is_ok(),
            "the stored path alone fits"
        );
        assert!(
            datablock_path(&joined(BLENDER_PATH_BYTES - 1), base).is_ok(),
            "a joined path one byte under the limit fits"
        );
    }

    #[test]
    fn tiled_image_paths_blender_would_misread_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
        fs::create_dir(dir.path().join("set<UDIM>")).expect("create tile directory");
        for name in [
            "albedo.1001.png",
            "50%.1001.png",
            "tex.<UVTILE>.png",
            "tex.u1_v1.png",
            "tex.10011.png",
            "set<UDIM>/albedo.1001.png",
        ] {
            fs::write(dir.path().join(name), b"image").expect("write tile");
        }
        assert_eq!(
            expand_udim(&path("albedo.<UDIM>.png"), true).expect("plain tiles"),
            [fs::canonicalize(dir.path().join("albedo.1001.png")).expect("canonical tile")]
        );
        for (name, expected) in [
            // Blender turns the path into a format string for the tile number.
            ("50%.<UDIM>.png", "must not contain `%`"),
            ("tex.<UVTILE>.png", "<UVTILE>"),
            // It reads `10011` as one number, which is no tile.
            ("tex.<UDIM>1.png", "a digit follows"),
            // Cycles reads this from the directory `set1001`.
            ("set<UDIM>/albedo.<UDIM>.png", "multiple UDIM tokens"),
        ] {
            let error = expand_udim(&path(name), true).expect_err(name);
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains(expected)),
                "{name}: {error}"
            );
        }
        // Blender formats the stored path, before `..` removes a part of it.
        for (stored, expected) in [
            ("//x%s/../tex.<UDIM>.png", "must not contain `%`"),
            ("//<UDIM>/../tex.<UDIM>.png", "multiple UDIM tokens"),
            ("//<UVTILE>/../tex.png", "<UVTILE>"),
            ("//<UDIM>1/../tex.png", "a digit follows"),
        ] {
            let error = check_tile_tokens(stored).expect_err(stored);
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains(expected)),
                "{stored}: {error}"
            );
        }
        for stored in [
            "//tex.<UDIM>.png",
            "//50%/tex.png",
            "//set<UDIM>/../tex.png",
        ] {
            check_tile_tokens(stored).expect(stored);
        }
    }

    /// Stand-ins for Blender datablocks: an image, any other datablock, and an image as the
    /// exporter checks read it, with its stored path and those of its packed files.
    const STAND_INS: &str = r"
from types import SimpleNamespace as N

def image(**changes):
    return N(**{'filepath': '//a.png', 'library': None, 'source': 'FILE',
                'is_multiview': False, 'packed_files': [], 'tiles': [N(number=1001)],
                **changes})

def block(filepath, **attributes):
    return N(filepath=filepath, library=None, **attributes)

def named(name, path, source='FILE', packed=()):
    return N(name=name, filepath_raw=path, source=source,
             packed_files=[N(filepath=path) for path in packed])
";

    /// `datablock_file` for the stand-in datablock that the Python expression `source` makes.
    /// It needs a Python that finds its standard library, but not Blender.
    fn stand_in_file(
        collection: &str,
        source: &str,
    ) -> result::Result<Option<DatablockFile>, String> {
        Python::initialize();
        Python::attach(|py| {
            let globals = PyDict::new(py);
            let builtins = py.import("builtins")?;
            builtins.call_method1("exec", (STAND_INS, &globals))?;
            let block = builtins.call_method1("eval", (source, &globals))?;
            datablock_file(collection, &block)
        })
        .map_err(|error: PyErr| error.to_string())
    }

    #[test]
    #[ignore = "requires the Python of the pinned Blender 5.3.0 runtime"]
    fn datablocks_are_scanned_when_blender_reads_their_path() {
        // The collection, the datablock, and whether the scan gets a file reference for it.
        let cases = [
            ("images", "image()", true),
            ("images", "image(filepath='')", false),
            // Blender opens a path of spaces as it stands.
            ("images", "image(filepath=' ')", true),
            // Blender's glTF exporter can read the path of a packed image. Blender has no
            // use for it unless the image is tiled, so it need not be one Blender can read.
            ("images", "image(packed_files=[0])", true),
            (
                "images",
                "image(filepath='//x%s/../a.<UDIM>.png', packed_files=[0])",
                true,
            ),
            // Blender drops packed files that are not one for each tile and reads the path.
            (
                "images",
                "image(packed_files=[0], tiles=[N(number=1001), N(number=1002)])",
                true,
            ),
            (
                "images",
                "image(packed_files=[0, 0], tiles=[N(number=1001), N(number=1002)])",
                true,
            ),
            (
                "images",
                "image(source='TILED', tiles=[N(number=1001), N(number=2000)])",
                true,
            ),
            ("images", "image(source='TILED', packed_files=[0])", true),
            // Only a tiled image reads its tile numbers.
            ("images", "image(tiles=[N(number=0)])", true),
            ("fonts", "block('<builtin>')", false),
            ("fonts", "block('//f.ttf', packed_file=None)", true),
            ("fonts", "block('//f.ttf', packed_file=0)", false),
            ("libraries", "block('//l.blend', packed_file=None)", true),
            ("libraries", "block('//l.blend', packed_file=0)", false),
            // A volume is read from its path whether or not a file is packed into it.
            (
                "volumes",
                "block('//v.vdb', packed_file=0, is_sequence=False)",
                true,
            ),
        ];
        for (collection, source, read) in cases {
            let file = stand_in_file(collection, source).expect(source);
            assert_eq!(file.is_some(), read, "{collection}: {source}");
        }
        let linked = stand_in_file("images", "image(library=N(filepath='//library.blend'))")
            .expect("a linked image")
            .expect("a file");
        assert_eq!(
            (linked.raw.as_str(), linked.library.as_deref(), linked.image),
            ("//a.png", Some("//library.blend"), true),
            "a linked image keeps its stored path and the stored path of its library"
        );
        // The files of an image need not exist once Blender reads it from the files packed
        // into it.
        for (source, packed) in [
            ("image()", false),
            ("image(packed_files=[0])", true),
            ("image(source='TILED')", false),
            ("image(source='TILED', packed_files=[0])", true),
            (
                "image(source='TILED', packed_files=[0], tiles=[N(number=1001), N(number=1002)])",
                false,
            ),
        ] {
            let file = stand_in_file("images", source)
                .expect(source)
                .expect("a file");
            assert_eq!(file.packed, packed, "{source}");
        }
        // Blender reads an Alembic archive by itself and any other cache file as a USD stage.
        for (path, stage) in [("//c.abc", false), ("//c.ABC", false), ("//c.usdc", true)] {
            let source = format!("block({path:?}, is_sequence=False, layers=[])");
            let file = stand_in_file("cache_files", &source)
                .expect(path)
                .expect("a file");
            assert_eq!((file.stage, file.image), (stage, false), "{path}");
        }
    }

    #[test]
    #[ignore = "requires the Python of the pinned Blender 5.3.0 runtime"]
    fn datablocks_that_read_further_files_are_rejected() {
        let cases = [
            ("images", "image(source='MOVIE')", "is a movie"),
            // Packing does not keep Blender from reading the frames or the views.
            (
                "images",
                "image(source='SEQUENCE', packed_files=[0])",
                "is an image sequence",
            ),
            (
                "images",
                "image(is_multiview=True, packed_files=[0])",
                "is a multiview image",
            ),
            (
                "images",
                "image(source='TILED', tiles=[N(number=1001), N(number=2001)])",
                "a tile outside 1001 to 2000",
            ),
            (
                "images",
                "image(source='TILED', tiles=[N(number=0)])",
                "a tile outside 1001 to 2000",
            ),
            // The exporter numbers the tiles of other images after those of an image
            // without a path.
            (
                "images",
                "image(name='T', filepath='', source='TILED', tiles=[N(number=10345)])",
                "image 'T' has a tile outside 1001 to 2000",
            ),
            // Blender formats the stored path of a tiled image, packed or not.
            (
                "images",
                "image(source='TILED', filepath='//x%s/../a.<UDIM>.png', packed_files=[0])",
                "must not contain `%`",
            ),
            (
                "images",
                "image(filepath='//<UDIM>/../a.<UDIM>.png')",
                "multiple UDIM tokens",
            ),
            (
                "volumes",
                "block('//v.vdb', packed_file=None, is_sequence=True)",
                "is a volume sequence",
            ),
            ("sounds", "block('//s.wav', packed_file=0)", "is a sound"),
            ("movieclips", "block('//m.mp4')", "is a movie clip"),
            (
                "cache_files",
                "block('//c.abc', is_sequence=True, layers=[])",
                "is a cache sequence",
            ),
            (
                "cache_files",
                "block('//c.abc', is_sequence=False, layers=[0])",
                "is a cache file with layers",
            ),
        ];
        for (collection, source, expected) in cases {
            let error = stand_in_file(collection, source).err().expect(source);
            assert!(error.contains(expected), "{collection}: {source}: {error}");
        }
    }

    #[test]
    #[ignore = "requires the Python of the pinned Blender 5.3.0 runtime"]
    fn objects_that_simulate_are_rejected() {
        let reject = |source: &str| {
            Python::initialize();
            Python::attach(|py| {
                let globals = PyDict::new(py);
                let builtins = py.import("builtins")?;
                builtins.call_method1("exec", (STAND_INS, &globals))?;
                reject_simulations(&builtins.call_method1("eval", (source, &globals))?)
            })
            .map_err(|error: PyErr| error.to_string())
        };
        for source in [
            "N(objects=[])",
            "N(objects=[N(name='Plain', modifiers=[])])",
            "N(objects=[N(name='Plain', modifiers=[N(type='SUBSURF'), N(type='NODES')])])",
            // Blender lists the path of these two, so the scan can compare it.
            "N(objects=[N(name='Plain', modifiers=[N(type='OCEAN'), N(type='MESH_CACHE')])])",
        ] {
            reject(source).expect(source);
        }
        for kind in [
            "CLOTH",
            "SOFT_BODY",
            "FLUID",
            "DYNAMIC_PAINT",
            "PARTICLE_SYSTEM",
        ] {
            let source = format!(
                "N(objects=[N(name='Plain', modifiers=[]), N(name='Owner', \
                 modifiers=[N(type='ARMATURE'), N(type='{kind}')])])"
            );
            let error = reject(&source).expect_err(&source);
            assert!(
                error.contains(&format!("object 'Owner' simulates with a {kind} modifier")),
                "{kind}: {error}"
            );
        }
    }

    #[test]
    #[ignore = "requires the Python of the pinned Blender 5.3.0 runtime"]
    fn tiled_and_pathless_images_are_found() {
        let read = |source: &str| {
            Python::initialize();
            Python::attach(|py| {
                let globals = PyDict::new(py);
                let builtins = py.import("builtins")?;
                builtins.call_method1("exec", (STAND_INS, &globals))?;
                let data = builtins.call_method1("eval", (source, &globals))?;
                Ok((has_tiled_image(&data)?, named_images(&data)?))
            })
            .map_err(|error: PyErr| error.to_string())
            .expect(source)
        };
        let image = |name: &str, tiled| (name.to_owned(), tiled);
        // The images, whether one is tiled, and those the USD exporter names a file after.
        let cases = [
            ("[]", false, vec![]),
            ("[named('A', '//a.png')]", false, vec![]),
            (
                "[named('A', '//a.png', packed=['//a.png']), named('B', '')]",
                false,
                vec![image("B", false)],
            ),
            // The exporter names a packed file that has no path after the image.
            (
                "[named('A', '//a.png', packed=['//a.png', ''])]",
                false,
                vec![image("A", false)],
            ),
            (
                "[named('A', '', packed=['//a.png']), named('T', '//t.<UDIM>.png', 'TILED')]",
                true,
                vec![image("A", false)],
            ),
            (
                "[named('A', '//a.png'), named('T', '', 'TILED')]",
                true,
                vec![image("T", true)],
            ),
        ];
        for (images, tiled, named) in cases {
            assert_eq!(
                read(&format!("N(images={images})")),
                (tiled, named),
                "{images}"
            );
        }
    }

    /// A directory with the files and the symlink that the exporter tests read.
    #[cfg(unix)]
    fn exporter_fixture() -> (TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = fs::canonicalize(dir.path()).expect("canonical directory");
        for directory in ["sub/deep", "library", "main"] {
            fs::create_dir_all(root.join(directory)).expect("create directory");
        }
        unix_fs::symlink("sub/deep", root.join("link")).expect("create directory symlink");
        for name in [
            "plain.png",
            "a.png",
            "sub/a.png",
            "only.png",
            "library/b.png",
            "main/b.png",
            "library/lonely.png",
            "t.1001.png",
            "t.1002.png",
            "sub/t.1002.png",
            "library/t.1001.png",
            "main/t.1001.png",
            "u.1100.png",
            "sub/u.1100.png",
            "main/sub\\c.png",
            "clip.mov",
            "s.1001.png",
            "sub/deep/x.png",
        ] {
            fs::write(root.join(name), name).expect("write image");
        }
        for (target, link) in [("plain.png", "alias.png"), ("s.1001.png", "s.1002.png")] {
            unix_fs::symlink(target, root.join(link)).expect("create file symlink");
        }
        (dir, root)
    }

    /// An image named `Image` that stores the path `raw` and whose file the exporter reads
    /// at `exported`.
    #[cfg(unix)]
    fn exported_image(
        raw: &str,
        library: Option<&str>,
        exported: &str,
        tiles: &[i64],
        packed: bool,
    ) -> ExportedImage {
        ExportedImage {
            name: "Image".to_owned(),
            raw: raw.to_owned(),
            library: library.map(str::to_owned),
            exported: exported.to_owned(),
            tiles: tiles.to_vec(),
            packed,
        }
    }

    /// Assert that the exporter would read `misread`, a file under `root`, in place of
    /// Blender's file for `image`, or that it reads no other file.
    #[cfg(unix)]
    fn assert_exporter_read(
        root: &Path,
        image: &ExportedImage,
        beside_tiled: bool,
        misread: Option<&str>,
    ) {
        let main = root.join("main/main.blend").to_string_lossy().into_owned();
        let result = check_exported_image(&main, image, beside_tiled);
        match misread {
            Some(file) => {
                let error = result.expect_err(&image.raw).to_string();
                assert!(
                    error.contains("glTF exporter would read image \"Image\" from")
                        && error.contains(root.join(file).to_string_lossy().as_ref()),
                    "{}: {error}",
                    image.raw
                );
            }
            None => result.expect(&image.raw),
        }
    }

    #[cfg(unix)]
    #[test]
    fn gltf_exporter_reads_are_compared_with_blenders() {
        let (_dir, root) = exporter_fixture();
        let text = |path: &str| root.join(path).to_string_lossy().into_owned();
        // An image whose stored path has no `//`, which the exporter opens as it is.
        let plain =
            |path: &str, packed| exported_image(&text(path), None, &text(path), &[1001], packed);
        let linked = |raw: &str, exported: &str| {
            let library = Some("//../library/l.blend");
            exported_image(raw, library, &text(exported), &[1001], false)
        };
        // The image, and the file the exporter would read in place of Blender's, if any.
        let cases = [
            (plain("plain.png", false), None),
            (plain("sub/../plain.png", false), None),
            // Blender resolves `..` by name, the exporter after the symlink.
            (plain("link/../a.png", false), Some("sub/a.png")),
            // The exporter reads no file that it does not find, and a directory is no file.
            (plain("link/../only.png", false), None),
            (plain("link/../deep", false), None),
            // Blender reads `//` as the directory of the library, the exporter as that of
            // the open file.
            (linked("//b.png", "main/b.png"), Some("main/b.png")),
            (linked("//lonely.png", "main/lonely.png"), None),
            // Without a tiled image Blender loads no image by its name, so a file that only
            // its reading of the name finds is not read.
            (linked("//nope/../b.png", "main/nope/../b.png"), None),
            // Blender reads `\` as `/`, the exporter as a part of the name.
            (
                exported_image(
                    "//sub\\c.png",
                    None,
                    &text("main/sub\\c.png"),
                    &[1001],
                    false,
                ),
                Some("main/sub\\c.png"),
            ),
            // Without a tiled image in the project, the exporter takes a packed image from
            // memory, asks for no tile and has Blender load no file.
            (plain("main/nope/../b.png", true), None),
            (plain("link/../a.png", true), None),
            (plain("link/../t.<UDIM>.png", false), None),
            (plain("clip.mov", false), None),
            // The scan lists regular files only, and Python would open a device.
            (plain("/dev/null", false), Some("/dev/null")),
        ];
        for (image, misread) in cases {
            assert_exporter_read(&root, &image, false, misread);
        }
    }

    #[cfg(unix)]
    #[test]
    fn gltf_exporter_loads_every_image_beside_a_tiled_one() {
        let (_dir, root) = exporter_fixture();
        let text = |path: &str| root.join(path).to_string_lossy().into_owned();
        let plain =
            |path: &str, packed| exported_image(&text(path), None, &text(path), &[1001], packed);
        let tiled = |path: &str, tiles: &[i64], packed| {
            exported_image(&text(path), None, &text(path), tiles, packed)
        };
        let linked = |raw: &str, exported: &str, packed| {
            let library = Some("//../library/l.blend");
            exported_image(raw, library, &text(exported), &[1001], packed)
        };
        let odd = |raw: &str, packed| exported_image(raw, None, raw, &[1001], packed);
        let cases = [
            (tiled("t.<UDIM>.png", &[1001, 1002], false), None),
            // The exporter numbers tiles after the first tiled image of a material, so it
            // asks for the second tile of an image that stores one. Python opens the tile
            // files, packed or not.
            (
                tiled("link/../t.<UDIM>.png", &[1001], false),
                Some("sub/t.1002.png"),
            ),
            (
                tiled("link/../t.<UDIM>.png", &[1001], true),
                Some("sub/t.1002.png"),
            ),
            // It asks for no tile above 1099. One that the image stores is checked anyway.
            (tiled("link/../u.<UDIM>.png", &[1001], false), None),
            (
                tiled("link/../u.<UDIM>.png", &[1001, 1100], false),
                Some("sub/u.1100.png"),
            ),
            // The exporter treats every image of the material as tiled, so Python opens the
            // path of a packed image too and resolves `..` after the symlink.
            (plain("link/../a.png", false), Some("sub/a.png")),
            (plain("link/../a.png", true), Some("sub/a.png")),
            // Blender loads the image as well and resolves `..` by name. That finds the file
            // the scan lists, unless the image is of a library.
            (plain("plain.png", true), None),
            (plain("main/nope/../b.png", true), None),
            (
                linked("//nope/../b.png", "main/nope/../b.png", true),
                Some("main/b.png"),
            ),
            // Blender asks for the tiles of an image that is not tiled too.
            (
                linked("//nope/../t.<UDIM>.png", "main/nope/../t.<UDIM>.png", false),
                Some("main/t.1001.png"),
            ),
            // The scan lists no file for a packed image whose path Blender would format
            // differently, so a file that the exporter finds through it is another.
            (
                exported_image(
                    "//x%s/../t.<UDIM>.png",
                    None,
                    &text("main/x%s/../t.<UDIM>.png"),
                    &[1001],
                    true,
                ),
                Some("main/t.1001.png"),
            ),
            // A path that Blender would not open as written names no file, here or under
            // the root.
            (odd("C:\\tex\\a.png", true), None),
            // Blender would open a device, which the scan never lists.
            (odd("/dev/null", true), Some("/dev/null")),
        ];
        for (image, misread) in cases {
            assert_exporter_read(&root, &image, true, misread);
        }
        // Blender loads a file of a movie's name as a movie and rewrites a network path.
        // It reads the path of an image that is not packed.
        for (image, expected) in [
            (plain("clip.mov", false), "movie files are not supported"),
            (plain("clip.mov", true), "movie files are not supported"),
            (
                odd("\\\\host\\a.png", true),
                "not a path it opens as written",
            ),
            (
                odd("C:\\tex\\a.png", false),
                "not a path it opens as written",
            ),
        ] {
            let error = check_exported_image(&text("main/main.blend"), &image, true)
                .expect_err(&image.raw)
                .to_string();
            assert!(error.contains(expected), "{}: {error}", image.raw);
        }
        // The paths the exporter looks at when Blender loads the name too, and when Python
        // alone opens it.
        for (loaded, expected) in [
            (true, vec!["C:\\tex\\a.png", "/c/tex/a.png"]),
            (false, vec!["C:\\tex\\a.png"]),
        ] {
            assert_eq!(
                exporter_reads("C:\\tex\\a.png", "", loaded).expect("a drive letter"),
                expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(),
                "loaded: {loaded}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn usd_exporter_copies_no_symbolic_link() {
        let (_dir, root) = exporter_fixture();
        let text = |path: &str| root.join(path).to_string_lossy().into_owned();
        let main = text("main/main.blend");
        let image = |path: &str, tiles: &[i64], packed| {
            exported_image(&text(path), None, &text(path), tiles, packed)
        };
        for image in [
            image("plain.png", &[1001], false),
            image("missing.png", &[1001], false),
            image("s.<UDIM>.png", &[1001], false),
            // A file in a linked directory is copied as a file.
            image("link/../a.png", &[1001], false),
            image("link/x.png", &[1001], false),
            // The exporter writes the bytes packed into an image.
            image("alias.png", &[1001], true),
            image("s.<UDIM>.png", &[1001, 1002], true),
        ] {
            check_usd_image_copy(&main, &image).expect(&image.raw);
        }
        // It copies the file of any other image, and every tile file of a tiled one.
        for (image, link) in [
            (image("alias.png", &[1001], false), "alias.png"),
            (image("alias.png", &[], false), "alias.png"),
            (image("s.<UDIM>.png", &[1001, 1002], false), "s.1002.png"),
        ] {
            let error = check_usd_image_copy(&main, &image)
                .expect_err(&image.raw)
                .to_string();
            assert!(
                error.contains("USD exporter would copy image \"Image\" as the symbolic link")
                    && error.contains(&text(link)),
                "{}: {error}",
                image.raw
            );
        }
        // Blender reads the path of an image that is not packed.
        let odd = exported_image("C:\\tex\\a.png", None, "C:\\tex\\a.png", &[1001], false);
        let error = check_usd_image_copy(&main, &odd)
            .expect_err("a drive letter")
            .to_string();
        assert!(error.contains("not a path it opens as written"), "{error}");
    }

    #[test]
    fn packed_images_are_listed_beside_a_tiled_image() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = fs::canonicalize(dir.path()).expect("canonical directory");
        for name in ["a.png", "t.1001.png", "t.1002.png"] {
            fs::write(root.join(name), name).expect("write image");
        }
        let image = |raw: &str, packed| DatablockFile {
            raw: raw.to_owned(),
            library: None,
            image: true,
            stage: false,
            packed,
        };
        let scan_in = |main: &str, files: Vec<DatablockFile>, tiled| {
            let project = ProjectFiles {
                main: root.join(main).to_string_lossy().into_owned(),
                files,
                listed: Vec::new(),
                tiled,
            };
            project_paths(&project, &BTreeSet::new())
        };
        let scan = |files, tiled| scan_in("main.blend", files, tiled);
        let files = |names: &[&str]| names.iter().map(|name| root.join(name)).collect::<Vec<_>>();
        // The images, whether the project has a tiled one, and the files that the scan lists.
        let cases = [
            (vec![image("//a.png", false)], false, files(&["a.png"])),
            // Blender reads no file for a packed image. Its glTF exporter does beside a
            // tiled image.
            (vec![image("//a.png", true)], false, files(&[])),
            (vec![image("//a.png", true)], true, files(&["a.png"])),
            (
                vec![image("//t.<UDIM>.png", true)],
                true,
                files(&["t.1001.png", "t.1002.png"]),
            ),
            // None of these files has to exist, and a path that Blender would misread, or
            // that names a directory, names none.
            (
                vec![image("//missing.png", true), image("//m.<UDIM>.png", true)],
                true,
                files(&[]),
            ),
            (
                vec![
                    image("C:\\tex\\a.png", true),
                    image("//<UVTILE>.png", true),
                    image("//x%s/../t.<UDIM>.png", true),
                    image("//d<UDIM>/a.png", true),
                    image("//", true),
                ],
                true,
                files(&[]),
            ),
        ];
        for (index, (images, tiled, expected)) in cases.into_iter().enumerate() {
            assert_eq!(
                scan(images, tiled).expect("a scan"),
                expected,
                "case {index}"
            );
        }
        // Blender formats the resolved path of a tile too, here with the `%` of a directory.
        assert_eq!(
            scan_in("50%/main.blend", vec![image("//t.<UDIM>.png", true)], true).expect("a scan"),
            files(&[]),
            "a resolved path with `%`"
        );
        // Blender reads the path of an image that is not packed.
        for raw in ["C:\\tex\\a.png", "//<UVTILE>.png", "//missing.png", "//"] {
            assert!(scan(vec![image(raw, false)], true).is_err(), "{raw}");
        }
    }

    #[test]
    fn usd_exporter_file_names_are_plain() {
        for (name, tiled) in [
            ("Image", false),
            ("a.b c", true),
            ("50%", false),
            ("..", false),
            ("a.<UDIM>", true),
            ("a.<UDIM>.<UDIM>", false),
        ] {
            check_usd_image_name(name, tiled).expect(name);
        }
        // A separator leads out of the textures directory, and the exporter makes a format
        // string of the name of a tiled image.
        for (name, tiled) in [
            ("../x", false),
            ("a/b", true),
            ("..\\x", false),
            ("50%", true),
            ("a.<UDIM>.<UDIM>", true),
            ("a.<UVTILE>", true),
        ] {
            let error = check_usd_image_name(name, tiled).expect_err(name);
            assert!(
                matches!(&error, Error::Unsupported(message)
                    if message.contains("USD exporter would name a file after image")),
                "{name}: {error}"
            );
        }
    }

    #[test]
    fn import_paths_blender_would_cut_short_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let mut nested = fs::canonicalize(dir.path()).expect("canonical directory");
        let short = nested.join("mesh.obj");
        fs::write(&short, "v 0 0 0\n").expect("write OBJ");
        assert_eq!(canonical_import(&short).expect("short path"), short);
        while nested.as_os_str().len() < BLENDER_PATH_BYTES {
            nested.push("d".repeat(200));
        }
        fs::create_dir_all(&nested).expect("create nested directories");
        let long = nested.join("mesh.obj");
        fs::write(&long, "v 0 0 0\n").expect("write OBJ");
        let error = canonical_import(&long).expect_err("overlong import path");
        assert!(
            matches!(&error, Error::Unsupported(message) if message.contains("too long")),
            "{error}"
        );
    }

    #[test]
    fn default_material_library_name_follows_blender() {
        for (obj, library) in [
            ("mesh.obj", "mesh.mtl"),
            ("a.b.OBJ", "a.b.mtl"),
            // Leading dots belong to the name, not to an extension.
            (".obj", ".obj.mtl"),
            ("..obj", "..obj.mtl"),
            ("..a.obj", "..a.mtl"),
        ] {
            assert_eq!(
                default_mtl_library(&Path::new("/import").join(obj)).expect(obj),
                Path::new("/import").join(library),
                "{obj}"
            );
        }
        // Blender keeps the OBJ path when the library path does not fit its buffer.
        let obj = |bytes: usize, name: &str| {
            PathBuf::from(format!("/{}/{name}", "d".repeat(bytes - name.len() - 2)))
        };
        assert!(
            default_mtl_library(&obj(BLENDER_PATH_BYTES - 5, "..obj")).is_ok(),
            "a library path one byte under the limit fits"
        );
        assert!(
            default_mtl_library(&obj(BLENDER_PATH_BYTES - 4, "..obj")).is_err(),
            "Blender would read the OBJ file as its own library"
        );
        assert!(
            default_mtl_library(&obj(BLENDER_PATH_BYTES - 1, "mesh.obj")).is_ok(),
            "replacing an extension of the same length always fits"
        );
    }

    #[test]
    fn image_references_follow_blenders_image_loader() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir(&import_dir).expect("create import directory");
        let write = |name: &str| {
            fs::write(import_dir.join(name), b"data").expect("dependency fixture operation");
            fs::canonicalize(import_dir.join(name)).expect("canonical fixture")
        };
        let literal = write("albedo.<UDIM>.png");
        let tile = write("albedo.1001.png");
        write("mesh.1001.bin");
        let clip = write("clip.MP4");
        let scene = import_dir.join("scene.gltf");
        // Blender opens a file of the literal name first and the tiles when that fails.
        assert_eq!(
            resolve_local_uris("albedo.<UDIM>.png", &scene, Reference::Image).expect("image"),
            [tile, literal.clone()]
        );
        // A buffer is opened under its name as written: never as tiles, whatever its ending.
        assert_eq!(
            resolve_local_uris("albedo.<UDIM>.png", &scene, Reference::File).expect("buffer"),
            [literal]
        );
        assert_eq!(
            resolve_local_uris("clip.MP4", &scene, Reference::File).expect("buffer"),
            [clip]
        );
        for (uri, kind, expected) in [
            ("mesh.<UDIM>.bin", Reference::File, "cannot resolve"),
            (
                "clip.MP4",
                Reference::Image,
                "movie files are not supported",
            ),
        ] {
            let error = resolve_local_uris(uri, &scene, kind).expect_err(uri);
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains(expected)),
                "{uri}: {error}"
            );
        }

        // The literal name counts even when tiles exist and it leads out of the directory.
        fs::write(dir.path().join("outside.png"), b"outside").expect("outside file");
        write("normal.1001.png");
        unix_fs::symlink("../outside.png", import_dir.join("normal.<UDIM>.png"))
            .expect("create texture symlink");
        fs::write(&scene, br#"{"images":[{"uri":"normal.<UDIM>.png"}]}"#).expect("write glTF");
        let error = scan_import_sidecars(&scene).expect_err("literal UDIM name outside");
        assert!(
            matches!(&error, Error::Unsupported(message) if message.contains("outside.png")),
            "{error}"
        );
    }

    #[test]
    fn unreadable_dependencies_and_backslash_import_paths_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let obj = dir.path().join("mesh.obj");
        let texture = dir.path().join("tex.png");
        fs::write(&obj, "v 0 0 0\n").expect("write OBJ");
        fs::write(dir.path().join("mesh.mtl"), "newmtl m\nmap_Kd tex.png\n").expect("write MTL");
        fs::write(&texture, b"image").expect("write texture");
        fs::set_permissions(&texture, Permissions::from_mode(0o000)).expect("lock texture");
        // A privileged user reads the file anyway.
        if File::open(&texture).is_err() {
            let error = scan_import_sidecars(&obj).expect_err("unreadable texture");
            assert!(
                matches!(&error, Error::Unsupported(message) if message.contains("cannot read")),
                "Blender looks elsewhere for a texture it cannot open: {error}"
            );
        }
        fs::set_permissions(&texture, Permissions::from_mode(0o644)).expect("unlock texture");
        scan_import_sidecars(&obj).expect("readable texture");

        // Blender reads `\` as `/` in the paths it derives from the import path.
        let odd = dir.path().join("odd\\name.obj");
        fs::write(&odd, "v 0 0 0\n").expect("write OBJ");
        let error = scan_import_sidecars(&odd).expect_err("backslash in the import path");
        assert!(
            matches!(&error, Error::Unsupported(message)
                if message.contains("without a backslash")),
            "{error}"
        );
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

        // A reference that leaves the directory by name fails before any file is looked up.
        fs::write(&scene, br#"{"buffers":[{"uri":"../missing/none.bin"}]}"#)
            .expect("write escaping glTF");
        assert!(
            matches!(scan_import_sidecars(&scene), Err(Error::Unsupported(ref message))
            if message.contains("outside allowed import directories"))
        );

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

    #[cfg(unix)]
    #[test]
    fn parent_references_after_a_symlinked_directory_resolve_by_name() {
        // Blender resolves `..` by name before it opens a path, so after `link` it names the
        // directory that holds the link, not the parent of the link's target.
        let dir = tempfile::tempdir().expect("temporary directory");
        let import_dir = dir.path().join("asset");
        fs::create_dir_all(import_dir.join("sub/deep")).expect("create nested directory");
        unix_fs::symlink("sub/deep", import_dir.join("link")).expect("create directory symlink");
        let write = |path: &str, text: &str| {
            fs::write(import_dir.join(path), text).expect("dependency fixture operation");
            canonical_file(&import_dir.join(path)).expect("canonical fixture")
        };
        let texture = write("tex.png", "inside");
        write("sub/tex.png", "decoy");
        // The decoy is what a resolution through the link's target would find.
        write("secret.png", "decoy");
        fs::write(dir.path().join("secret.png"), b"outside").expect("outside file");

        let scene = import_dir.join("scene.gltf");
        fs::write(&scene, br#"{"images":[{"uri":"link/../tex.png"}]}"#).expect("write glTF");
        assert_eq!(
            scan_import_sidecars(&scene).expect("texture beside the link"),
            BTreeSet::from([texture.clone()]),
            "a glTF reference resolves by name"
        );
        fs::write(&scene, br#"{"images":[{"uri":"link/../../secret.png"}]}"#).expect("write glTF");
        let error = scan_import_sidecars(&scene).expect_err("glTF escape through a link");
        assert!(
            matches!(&error, Error::Unsupported(message)
                if message.contains("outside allowed import directories")),
            "a glTF reference that leaves the directory by name is rejected: {error}"
        );

        let obj = import_dir.join("mesh.obj");
        let library = write("sub/deep/inner.mtl", "newmtl m\nmap_Kd ../tex.png\n");
        fs::write(&obj, "mtllib link/inner.mtl\n").expect("write OBJ");
        assert_eq!(
            scan_import_sidecars(&obj).expect("library through the link"),
            BTreeSet::from([library, texture]),
            "a texture resolves by name from the path the library was opened at"
        );
        write("sub/deep/inner.mtl", "newmtl m\nmap_Kd ../../secret.png\n");
        let error = scan_import_sidecars(&obj).expect_err("MTL escape through a link");
        assert!(
            matches!(&error, Error::Unsupported(message)
                if message.contains("outside allowed import directories")),
            "a texture that leaves the directory by name is rejected: {error}"
        );
        write("lib.mtl", "newmtl m\n");
        write("sub/lib.mtl", "newmtl decoy\n");
        fs::write(&obj, "mtllib link/../lib.mtl\n").expect("write OBJ");
        assert_eq!(
            scan_import_sidecars(&obj).expect("library beside the link"),
            BTreeSet::from([canonical_file(&import_dir.join("lib.mtl")).expect("canonical")]),
            "a library name resolves by name"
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
        let path = |name: &str| dir.path().join(name).to_string_lossy().into_owned();
        let tiles = [
            fs::canonicalize(&first).expect("dependency fixture operation"),
            fs::canonicalize(second).expect("dependency fixture operation"),
            fs::canonicalize(last).expect("dependency fixture operation"),
        ];
        for required in [true, false] {
            assert_eq!(
                expand_udim(&path("albedo.<UDIM>.png"), required)
                    .expect("dependency fixture operation"),
                tiles,
                "required: {required}"
            );
            assert_eq!(
                expand_udim(&path("albedo.1001.png"), required)
                    .expect("dependency fixture operation"),
                tiles[..1],
                "required: {required}"
            );
        }
        // A file that Blender reads must exist and be a file. One that only its glTF
        // exporter would read need not. The empty name is the directory.
        for name in [
            "missing.<UDIM>.png",
            "missing.png",
            "missing/albedo.<UDIM>.png",
            "",
        ] {
            assert!(expand_udim(&path(name), true).is_err(), "{name}");
            assert_eq!(
                expand_udim(&path(name), false).expect(name),
                Vec::<PathBuf>::new(),
                "{name}"
            );
        }
    }

    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime with usd-core 26.11"]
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
            .run(|access| {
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

    /// Run `script` in a new empty project, with the paths `existing` and `missing` as its
    /// globals.
    fn author_project(session: &BlenderSession, script: &str, existing: &Path, missing: &Path) {
        let _empty = BlendProject::empty(session).expect("clear fixture project");
        session
            .run(|access| {
                let py = access.raw_python();
                let globals = PyDict::new(py);
                globals.set_item("existing", existing.to_string_lossy().as_ref())?;
                globals.set_item("missing", missing.to_string_lossy().as_ref())?;
                py.import("builtins")?
                    .call_method1("exec", (format!("import bpy, os\n{script}"), globals))?;
                Ok(())
            })
            .expect("author the fixture inside Blender Python");
    }

    /// Run `script` as `author_project` does and scan what the project stores.
    fn scan_authored_project(
        session: &BlenderSession,
        script: &str,
        existing: &Path,
        missing: &Path,
    ) -> Result<Vec<PathBuf>> {
        author_project(session, script, existing, missing);
        discover_blender_paths(session, &BTreeSet::new())
    }

    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn datablocks_are_scanned_as_blender_stores_them() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = fs::canonicalize(dir.path()).expect("dependency fixture operation");
        let existing = root.join("existing.data");
        let missing = root.join("missing.data");
        fs::write(&existing, b"data").expect("dependency fixture operation");
        let image = "image = bpy.data.images.load(existing)\n";
        let volume = "volume = bpy.data.volumes.new('Volume')\nvolume.filepath = existing\n";
        // What the scan finds: the file, nothing, or the reason it gives up.
        let file = Ok(vec![existing.clone()]);
        let nothing = Ok(Vec::new());
        let cases = [
            (image, "", file.clone()),
            (
                image,
                "image.source = 'SEQUENCE'\n",
                Err("is an image sequence"),
            ),
            (image, "image.source = 'MOVIE'\n", Err("is a movie")),
            // Blender uses the file packed into the image. Its glTF exporter loads the path
            // of every image beside a tiled one.
            (image, "image.pack()\n", nothing.clone()),
            (
                image,
                "image.pack()\nbpy.data.images.new('Tiles', 4, 4, tiled=True)\n",
                file.clone(),
            ),
            (
                image,
                "image.filepath_raw = '//x%s/../tile.<UDIM>.data'\n",
                Err("must not contain `%`"),
            ),
            (
                "",
                "bpy.data.images.new('Generated', 4, 4)\n",
                nothing.clone(),
            ),
            // A text curve uses the built-in font, which has no file.
            ("", "bpy.data.curves.new('Text', 'FONT')\n", nothing),
            ("", "bpy.data.sounds.load(existing)\n", Err("is a sound")),
            (
                "",
                "bpy.data.movieclips.load(existing)\n",
                Err("is a movie clip"),
            ),
            (volume, "", file),
            (
                volume,
                "volume.is_sequence = True\n",
                Err("is a volume sequence"),
            ),
        ];
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        for (setup, change, expected) in cases {
            let script = format!("{setup}{change}");
            let result = scan_authored_project(&session, &script, &existing, &missing);
            match expected {
                Ok(expected) => assert_eq!(result.expect(&script), expected, "{script}"),
                Err(expected) => {
                    let error = result.expect_err(&script);
                    assert!(error.to_string().contains(expected), "{script}: {error}");
                }
            }
        }
        // A linked image stores its path relative to its library.
        let linked = concat!(
            "library = existing + '.blend'\n",
            "image = bpy.data.images.load(existing)\n",
            "image.filepath_raw = '//existing.data'\n",
            "bpy.data.libraries.write(library, {image}, fake_user=True)\n",
            "bpy.data.images.remove(image)\n",
            "with bpy.data.libraries.load(library, link=True) as (source, target):\n",
            "    target.images = source.images\n",
        );
        assert_eq!(
            scan_authored_project(&session, linked, &existing, &missing).expect(linked),
            [existing.clone(), root.join("existing.data.blend")],
            "a linked image and its library"
        );
    }

    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn tiled_images_are_scanned_tile_by_tile() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = fs::canonicalize(dir.path()).expect("dependency fixture operation");
        let tiles = ["tile.1001.data", "tile.1002.data"].map(|name| root.join(name));
        let author = concat!(
            "tile = existing\n",
            "image = bpy.data.images.load(tile)\n",
            "image.source = 'TILED'\n",
            "image.filepath_raw = tile.replace('1001', '<UDIM>')\n",
            "image.tiles.new(1002)\n",
            "assert [tile.number for tile in image.tiles] == [1001, 1002]\n",
        );
        let pack = concat!(
            "image.pack()\n",
            "assert len(image.packed_files) == 2, len(image.packed_files)\n",
        );
        let remove = concat!(
            "os.remove(tile)\n",
            "os.remove(tile.replace('1001', '1002'))\n",
        );
        // The script, the tile files it starts with, and the files that the scan finds.
        let cases = [
            (author.to_owned(), &tiles[..], &tiles[..]),
            // Blender finds no file for the second tile and reads none.
            (author.to_owned(), &tiles[..1], &tiles[..1]),
            // Its glTF exporter reads the tile files of a packed tiled image that exist.
            (format!("{author}{pack}"), &tiles[..], &tiles[..]),
            (format!("{author}{pack}{remove}"), &tiles[..], &tiles[..0]),
        ];
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        for (script, written, expected) in cases {
            for tile in &tiles {
                if written.contains(tile) {
                    fs::write(tile, b"data").expect("dependency fixture operation");
                } else if tile.exists() {
                    fs::remove_file(tile).expect("dependency fixture operation");
                }
            }
            let found = scan_authored_project(&session, &script, &tiles[0], &tiles[1]);
            assert_eq!(found.expect(&script), expected, "{script}");
        }
        let _empty = BlendProject::empty(&session).expect("clear fixture project");
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn images_the_gltf_exporter_would_misread_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let root = fs::canonicalize(dir.path()).expect("dependency fixture operation");
        let existing = root.join("existing.data");
        let missing = root.join("missing.data");
        for directory in ["sub/deep", "main"] {
            fs::create_dir_all(root.join(directory)).expect("dependency fixture operation");
        }
        unix_fs::symlink("sub/deep", root.join("link")).expect("create directory symlink");
        for name in [
            "existing.data",
            "sub/existing.data",
            "main/existing.data",
            "tile.1001.data",
            "sub/tile.1001.data",
        ] {
            fs::write(root.join(name), name).expect("dependency fixture operation");
        }
        let image = "image = bpy.data.images.load(existing)\n";
        // Blender resolves `..` by name, the exporter after the symlink.
        let detour = concat!(
            "image.filepath_raw = os.path.join(os.path.dirname(existing), 'link', '..',",
            " 'existing.data')\n",
        );
        // Blender reads the image beside its library, the exporter beside the open file.
        let linked = concat!(
            "library = existing + '.blend'\n",
            "image.filepath_raw = '//existing.data'\n",
            "bpy.data.libraries.write(library, {image}, fake_user=True)\n",
            "bpy.data.images.remove(image)\n",
            "with bpy.data.libraries.load(library, link=True) as (source, target):\n",
            "    target.images = source.images\n",
            "main = os.path.join(os.path.dirname(existing), 'main', 'main.blend')\n",
            "bpy.ops.wm.save_as_mainfile(filepath=main)\n",
        );
        let tiles = "bpy.data.images.new('Tiles', 4, 4, tiled=True)\n";
        // A tiled image with one tile file, named directly and through the symlink.
        let udim = concat!(
            "image.source = 'TILED'\n",
            "image.filepath_raw = os.path.join(os.path.dirname(existing), 'tile.<UDIM>.data')\n",
        );
        let udim_detour = concat!(
            "image.source = 'TILED'\n",
            "image.filepath_raw = os.path.join(os.path.dirname(existing), 'link', '..',",
            " 'tile.<UDIM>.data')\n",
        );
        // The change to the image, and the file the exporter would read in place of
        // Blender's, if any.
        let cases = [
            (String::new(), None),
            (detour.to_owned(), Some("sub/existing.data")),
            // The exporter takes a packed image from memory. Beside a tiled image it treats
            // it as tiled: Python opens its path, and Blender loads it, which resolves `..`
            // by name but reads `//` as the directory of the open file.
            (format!("image.pack()\n{detour}"), None),
            (format!("image.pack()\n{linked}"), None),
            (
                format!("image.pack()\n{detour}{tiles}"),
                Some("sub/existing.data"),
            ),
            (
                format!("image.pack()\n{linked}{tiles}"),
                Some("main/existing.data"),
            ),
            (linked.to_owned(), Some("main/existing.data")),
            (udim.to_owned(), None),
            (udim_detour.to_owned(), Some("sub/tile.1001.data")),
        ];
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        for (change, misread) in cases {
            let script = format!("{image}{change}");
            author_project(&session, &script, &existing, &missing);
            let result = reject_gltf_exporter_misreads(&session);
            match misread {
                Some(file) => {
                    let error = result.expect_err(&script).to_string();
                    assert!(
                        error.contains("glTF exporter would read image")
                            && error.contains(root.join(file).to_string_lossy().as_ref()),
                        "{script}: {error}"
                    );
                }
                None => result.expect(&script),
            }
        }
        let _empty = BlendProject::empty(&session).expect("clear fixture project");
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn images_the_usd_exporter_names_files_after_are_checked() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let existing = dir.path().join("existing.data");
        let missing = dir.path().join("missing.data");
        fs::write(&existing, b"data").expect("dependency fixture operation");
        unix_fs::symlink("existing.data", dir.path().join("alias.data"))
            .expect("create file symlink");
        // An image without a stored path whose only packed file has none either.
        let packed = concat!(
            "image = bpy.data.images.new(name, 4, 4)\n",
            "image.pack(data=b'data', data_len=4)\n",
            "assert [file.filepath for file in image.packed_files] == [''], image.packed_files\n",
        );
        let alias = concat!(
            "image = bpy.data.images.load(os.path.join(os.path.dirname(existing),",
            " 'alias.data'))\n",
        );
        let named = Some("USD exporter would name a file after image");
        let copied = Some("USD exporter would copy image");
        // The script, and what the exporter would do that the check rejects, if anything.
        let cases = [
            (format!("name = 'Plain'\n{packed}"), None),
            (format!("name = '../../escaped'\n{packed}"), named),
            ("bpy.data.images.new('a/b', 4, 4)\n".to_owned(), named),
            (
                "bpy.data.images.new('50%', 4, 4, tiled=True)\n".to_owned(),
                named,
            ),
            (
                "bpy.data.images.new('a.<UDIM>.<UDIM>', 4, 4, tiled=True)\n".to_owned(),
                named,
            ),
            ("bpy.data.images.new('50%', 4, 4)\n".to_owned(), None),
            // The exporter names the file of an image with a stored path after that path.
            (
                "bpy.data.images.load(existing).name = 'a/b'\n".to_owned(),
                None,
            ),
            // It copies a link as a link, and writes the bytes packed into an image.
            (alias.to_owned(), copied),
            (format!("{alias}image.pack()\n"), None),
        ];
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        for (script, rejected) in cases {
            author_project(&session, &script, &existing, &missing);
            let result = reject_usd_exporter_escapes(&session);
            match rejected {
                Some(expected) => {
                    let error = result.expect_err(&script).to_string();
                    assert!(error.contains(expected), "{script}: {error}");
                }
                None => result.expect(&script),
            }
        }
        let _empty = BlendProject::empty(&session).expect("clear fixture project");
    }

    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn file_readers_that_no_datablock_names_are_rejected() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let existing = dir.path().join("existing.ies");
        let missing = dir.path().join("missing.ies");
        fs::write(&existing, b"IESNA:LM-63-2002\n").expect("dependency fixture operation");
        let geometry = "tree = bpy.data.node_groups.new('Reader', 'GeometryNodeTree')\n";
        let ies = concat!(
            "tree = bpy.data.node_groups.new('Reader', 'ShaderNodeTree')\n",
            "node = tree.nodes.new('ShaderNodeTexIES')\n",
        );
        let cache = concat!(
            "owner = bpy.data.objects.new('Owner', bpy.data.meshes.new('Mesh'))\n",
            "modifier = owner.modifiers.new('Cache', 'MESH_CACHE')\n",
        );
        let owner = "owner = bpy.data.objects.new('Owner', bpy.data.meshes.new('Mesh'))\n";
        let by_path = Some("reads a file by path");
        let not_followed = Some("does not follow");
        let cases = [
            // A simulation reads and writes cache files that Blender does not list.
            (
                owner,
                "owner.modifiers.new('Cloth', 'CLOTH')\n",
                Some("object 'Owner' simulates with a CLOTH modifier"),
            ),
            (
                owner,
                "owner.modifiers.new('Paint', 'DYNAMIC_PAINT')\n",
                Some("object 'Owner' simulates with a DYNAMIC_PAINT modifier"),
            ),
            (owner, "owner.modifiers.new('Smooth', 'SUBSURF')\n", None),
            (
                geometry,
                "tree.nodes.new('GeometryNodeImportText')\n",
                by_path,
            ),
            (
                geometry,
                "tree.nodes.new('GeometryNodeImportOBJ')\n",
                by_path,
            ),
            (geometry, "tree.nodes.new('GeometryNodeMeshCube')\n", None),
            (
                ies,
                "node.mode = 'EXTERNAL'\nnode.filepath = existing\n",
                not_followed,
            ),
            (
                ies,
                "node.mode = 'EXTERNAL'\nnode.filepath = missing\n",
                None,
            ),
            (
                ies,
                "node.mode = 'INTERNAL'\nnode.filepath = existing\n",
                None,
            ),
            (cache, "modifier.filepath = existing\n", not_followed),
            (cache, "modifier.filepath = missing\n", None),
        ];
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        for (setup, change, expected) in cases {
            let script = format!("{setup}{change}");
            let result = scan_authored_project(&session, &script, &existing, &missing);
            match expected {
                Some(expected) => {
                    let error = result.expect_err(change);
                    assert!(error.to_string().contains(expected), "{change}: {error}");
                }
                None => assert_eq!(result.expect(change), Vec::<PathBuf>::new(), "{change}"),
            }
        }
    }

    #[test]
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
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
                .run(|access| {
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
            .run(|access| {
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
    #[ignore = "requires pinned Blender 5.3.0 runtime"]
    fn nested_blend_closure_follows_linked_libraries_and_external_images() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let nested = dir.path().join("nested.blend");
        let root = dir.path().join("root.blend");
        let texture = dir.path().join("texture.png");
        let second = dir.path().join("sub").join("second.png");
        let movie = dir.path().join("movie.blend");
        fs::write(&texture, b"image").expect("dependency fixture operation");
        fs::create_dir(dir.path().join("sub")).expect("dependency fixture operation");
        fs::write(&second, b"image").expect("dependency fixture operation");
        let tiles =
            ["tile.1001.png", "tile.1002.png"].map(|name| dir.path().join("sub").join(name));
        for tile in &tiles {
            fs::write(tile, b"image").expect("dependency fixture operation");
        }
        Python::initialize();
        let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
        session
            .run(|access| {
                let py = access.raw_python();
                let globals = PyDict::new(py);
                globals.set_item("tile", tiles[0].to_string_lossy().as_ref())?;
                globals.set_item("nested", nested.to_string_lossy().as_ref())?;
                globals.set_item("root", root.to_string_lossy().as_ref())?;
                globals.set_item("texture", texture.to_string_lossy().as_ref())?;
                globals.set_item("second", second.to_string_lossy().as_ref())?;
                globals.set_item("movie", movie.to_string_lossy().as_ref())?;
                py.import("builtins")?.call_method1(
                    "exec",
                    (
                        concat!(
                            "import bpy\n",
                            // Blender reads this path as `sub/second.png` beside the library.
                            "second_image = bpy.data.images.load(second)\n",
                            "second_image.filepath_raw = '//' + chr(92) + 'sub' + chr(92)",
                            " + 'second.png'\n",
                            // A movie reads files that its path does not name.
                            "movie_image = bpy.data.images.load(texture)\n",
                            "movie_image.source = 'MOVIE'\n",
                            "bpy.data.libraries.write(movie, {movie_image}, fake_user=True)\n",
                            // The scan looks for the tiles of this path.
                            "tiled_image = bpy.data.images.load(tile)\n",
                            "tiled_image.source = 'TILED'\n",
                            "tiled_image.filepath_raw = '//sub/tile.<UDIM>.png'\n",
                            "image = bpy.data.images.load(texture)\n",
                            "bpy.data.libraries.write(nested, {image, second_image,",
                            " tiled_image}, fake_user=True)\n",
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
        assert!(
            found.contains(&fs::canonicalize(second).expect("dependency fixture operation")),
            "found: {found:?}"
        );
        for tile in tiles {
            assert!(
                found.contains(&fs::canonicalize(tile).expect("dependency fixture operation")),
                "found: {found:?}"
            );
        }
        let error = discover_nested_blend_paths(&session, &BTreeSet::from([movie]), None)
            .expect_err("a movie image must be rejected");
        assert!(
            error.to_string().contains("is a movie"),
            "unexpected error: {error}"
        );
    }
}
