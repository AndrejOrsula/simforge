//! Export plumbing: realized export meshes, output extensions and USDZ timestamp normalization.

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::generator::{self, BlenderGenerator};
use blr::pyo3::prelude::*;
use blr::pyo3::types::PyDict;
use simforge_core::{Error, OutputFormat, Result};

impl BlenderGenerator {
    /// Runs a Blender exporter on realized meshes named `<object>_mesh`.
    ///
    /// Each scene mesh object temporarily takes a copy of its evaluated mesh and its modifiers
    /// are hidden, so every exporter writes the evaluated geometry under a name that does not
    /// depend on how Blender built it. The scene is restored afterwards, also on failure.
    pub(super) fn with_export_meshes<T>(&self, export: impl FnOnce() -> Result<T>) -> Result<T> {
        let mut state = ExportMeshes::default();
        let prepared = self
            .session
            .with_python(|access| Ok(prepare_export_meshes(access.raw_python(), &mut state)?))
            .map_err(generator::backend);
        let result = prepared.and_then(|()| export());
        let restored = self
            .session
            .with_python(|access| Ok(restore_export_meshes(access.raw_python(), &mut state)?))
            .map_err(generator::backend);
        match (result, restored) {
            (Err(error), _) | (Ok(_), Err(error)) => Err(error),
            (Ok(value), Ok(())) => Ok(value),
        }
    }
}

/// Scene changes made for an export by [`prepare_export_meshes`], in the order they were made.
#[derive(Default)]
struct ExportMeshes {
    /// Meshes moved off a target name, with the names they held.
    renamed: Vec<(Py<PyAny>, String)>,
    /// Objects whose data was replaced, with their original data.
    swapped: Vec<(Py<PyAny>, Py<PyAny>)>,
    /// Hidden modifiers, with their viewport and render visibility.
    hidden: Vec<(Py<PyAny>, bool, bool)>,
    /// Realized meshes created for the export.
    created: Vec<Py<PyAny>>,
}

fn prepare_export_meshes(py: Python<'_>, state: &mut ExportMeshes) -> PyResult<()> {
    let bpy = py.import("bpy")?;
    let context = bpy.getattr("context")?;
    let meshes = bpy.getattr("data")?.getattr("meshes")?;
    let depsgraph = context.call_method0("evaluated_depsgraph_get")?;
    // Realize every object before changing any, so each copy comes from the generated scene.
    let realized = realize_export_meshes(py, &context, &meshes, &depsgraph, state)?;
    install_export_meshes(&meshes, &realized, state)?;
    context.getattr("view_layer")?.call_method0("update")?;
    Ok(())
}

/// Realizes evaluated meshes for all mesh objects in the Blender scene.
fn realize_export_meshes<'py>(
    py: Python<'py>,
    context: &Bound<'py, PyAny>,
    meshes: &Bound<'py, PyAny>,
    depsgraph: &Bound<'py, PyAny>,
    state: &mut ExportMeshes,
) -> PyResult<Vec<(Bound<'py, PyAny>, Bound<'py, PyAny>)>> {
    let mut realized = Vec::new();
    for object in context.getattr("scene")?.getattr("objects")?.try_iter()? {
        let object = object?;
        if let Some(mesh) = realize_object_mesh(py, meshes, depsgraph, &object, state)? {
            realized.push((object, mesh));
        }
    }
    Ok(realized)
}

/// Realizes the evaluated mesh of a single Blender object if its type is mesh.
fn realize_object_mesh<'py>(
    py: Python<'py>,
    meshes: &Bound<'py, PyAny>,
    depsgraph: &Bound<'py, PyAny>,
    object: &Bound<'py, PyAny>,
    state: &mut ExportMeshes,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    if object.getattr("type")?.extract::<String>()? != "MESH" {
        return Ok(None);
    }
    let evaluated = object.call_method1("evaluated_get", (depsgraph,))?;
    let options = PyDict::new(py);
    options.set_item("preserve_all_data_layers", true)?;
    options.set_item("depsgraph", depsgraph)?;
    let mesh = meshes.call_method("new_from_object", (evaluated,), Some(&options))?;
    state.created.push(mesh.clone().unbind());
    // A neutral name keeps realized copies off every target name until they take theirs.
    mesh.setattr("name", "SimForgeExportMesh")?;
    Ok(Some(mesh))
}

/// Replaces each object's mesh data with its realized copy and hides its modifiers.
fn install_export_meshes(
    meshes: &Bound<'_, PyAny>,
    realized: &[(Bound<'_, PyAny>, Bound<'_, PyAny>)],
    state: &mut ExportMeshes,
) -> PyResult<()> {
    for (object, mesh) in realized {
        install_export_mesh(meshes, object, mesh, state)?;
    }
    Ok(())
}

/// Installs a realized export mesh onto an object and hides its modifiers.
fn install_export_mesh(
    meshes: &Bound<'_, PyAny>,
    object: &Bound<'_, PyAny>,
    mesh: &Bound<'_, PyAny>,
    state: &mut ExportMeshes,
) -> PyResult<()> {
    let target = format!("{}_mesh", object.getattr("name")?.extract::<String>()?);
    let holder = meshes.call_method1("get", (target.as_str(),))?;
    if !holder.is_none() {
        state
            .renamed
            .push((holder.clone().unbind(), target.clone()));
        holder.setattr("name", "SimForgeExportHeld")?;
    }
    mesh.setattr("name", target.as_str())?;
    state
        .swapped
        .push((object.clone().unbind(), object.getattr("data")?.unbind()));
    object.setattr("data", mesh)?;
    hide_object_modifiers(object, state)
}

/// Records and disables viewport and render visibility for an object's modifiers.
fn hide_object_modifiers(object: &Bound<'_, PyAny>, state: &mut ExportMeshes) -> PyResult<()> {
    for modifier in object.getattr("modifiers")?.try_iter()? {
        hide_modifier(&modifier?, state)?;
    }
    Ok(())
}

/// Records and disables viewport and render visibility for a single modifier.
fn hide_modifier(modifier: &Bound<'_, PyAny>, state: &mut ExportMeshes) -> PyResult<()> {
    state.hidden.push((
        modifier.clone().unbind(),
        modifier.getattr("show_viewport")?.extract()?,
        modifier.getattr("show_render")?.extract()?,
    ));
    modifier.setattr("show_viewport", false)?;
    modifier.setattr("show_render", false)?;
    Ok(())
}

/// Undoes [`prepare_export_meshes`] in reverse order. Every step is attempted; the first error
/// is returned.
fn restore_export_meshes(py: Python<'_>, state: &mut ExportMeshes) -> PyResult<()> {
    fn keep_first(first: &mut Option<PyErr>, result: PyResult<()>) {
        if let Err(error) = result {
            first.get_or_insert(error);
        }
    }
    let mut first = None;
    for (modifier, viewport, render) in state.hidden.drain(..).rev() {
        let modifier = modifier.bind(py);
        keep_first(&mut first, modifier.setattr("show_viewport", viewport));
        keep_first(&mut first, modifier.setattr("show_render", render));
    }
    for (object, data) in state.swapped.drain(..).rev() {
        keep_first(&mut first, object.bind(py).setattr("data", data.bind(py)));
    }
    match py.import("bpy") {
        Ok(bpy) => {
            match bpy.getattr("data").and_then(|data| data.getattr("meshes")) {
                Ok(meshes) => {
                    for mesh in state.created.drain(..).rev() {
                        keep_first(
                            &mut first,
                            meshes.call_method1("remove", (mesh.bind(py),)).map(drop),
                        );
                    }
                }
                Err(error) => keep_first(&mut first, Err(error)),
            }
            for (mesh, name) in state.renamed.drain(..).rev() {
                keep_first(&mut first, mesh.bind(py).setattr("name", name));
            }
            keep_first(
                &mut first,
                bpy.getattr("context")
                    .and_then(|context| context.getattr("view_layer"))
                    .and_then(|layer| layer.call_method0("update"))
                    .map(drop),
            );
        }
        Err(error) => keep_first(&mut first, Err(error)),
    }
    first.map_or(Ok(()), Err)
}

/// MS-DOS time and date fields of 1980-01-01 00:00:00, the earliest ZIP timestamp.
const ZIP_EPOCH: [u8; 4] = [0x00, 0x00, 0x21, 0x00];
const ZIP_END_LENGTH: usize = 22;
const ZIP_ENTRY_LENGTH: usize = 46;

/// Non-ZIP64 central directory location and entry count parsed from an end record.
struct ZipDirectory {
    entries: u16,
    size: u32,
    offset: u32,
}

/// Replaces the wall-clock modification times that the USD exporter writes into a USDZ archive with
/// [`ZIP_EPOCH`], so no archive byte depends on the clock. Only the time and date
/// fields of the local and central headers change; an archive that needs ZIP64 records is
/// left unchanged. The exporter adds no extended-timestamp extra field (its only extra field
/// is the 0x1986 alignment padding), so these fields are the archive's only clock bytes.
pub(super) fn normalize_zip_timestamps(path: &Path) -> Result<()> {
    let mut file = fs::OpenOptions::new().read(true).write(true).open(path)?;
    let Some(dir) = read_zip_directory(&mut file, path)? else {
        return Ok(());
    };
    let mut directory = vec![0; dir.size as usize];
    file.seek(SeekFrom::Start(u64::from(dir.offset)))?;
    file.read_exact(&mut directory)?;
    let Some(locals) = normalize_central_directory(&mut directory, dir.entries, path)? else {
        return Ok(());
    };
    verify_local_headers(&mut file, &locals, dir.offset, path)?;
    write_normalized_timestamps(&mut file, &locals, dir.offset, &directory)
}

/// Builds a backend layout error for an unexpected USDZ archive structure.
fn zip_layout_error(path: &Path, reason: &str) -> Error {
    Error::Backend(format!(
        "USDZ archive {} has an unexpected ZIP layout: {reason}",
        path.display()
    ))
}

/// Reads a little-endian 16-bit integer from `bytes` at `at`.
fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// Reads a little-endian 32-bit integer from `bytes` at `at`.
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Reads and validates the non-ZIP64 central directory location from `file`.
fn read_zip_directory(file: &mut fs::File, path: &Path) -> Result<Option<ZipDirectory>> {
    let (tail_start, tail) = read_zip_tail(file, path)?;
    let end = find_zip_end_record(&tail, path)?;
    parse_zip_directory(&tail, tail_start, end, path)
}

/// Reads the end-of-central-directory search window from `file`.
fn read_zip_tail(file: &mut fs::File, path: &Path) -> Result<(u64, Vec<u8>)> {
    let length = file.metadata()?.len();
    let tail_length = length.min((ZIP_END_LENGTH + usize::from(u16::MAX)) as u64);
    let tail_start = length - tail_length;
    let mut tail =
        vec![0; usize::try_from(tail_length).map_err(|_| zip_layout_error(path, "tail size"))?];
    file.seek(SeekFrom::Start(tail_start))?;
    file.read_exact(&mut tail)?;
    Ok((tail_start, tail))
}

/// Locates the end-of-central-directory signature within `tail`.
fn find_zip_end_record(tail: &[u8], path: &Path) -> Result<usize> {
    (0..=tail.len().saturating_sub(ZIP_END_LENGTH))
        .rev()
        .find(|&at| {
            tail.len() >= ZIP_END_LENGTH
                && tail[at..at + 4] == *b"PK\x05\x06"
                && at + ZIP_END_LENGTH + usize::from(u16_at(tail, at + 20)) == tail.len()
        })
        .ok_or_else(|| zip_layout_error(path, "no end of central directory record"))
}

/// Parses the non-ZIP64 central directory metadata from an end record.
fn parse_zip_directory(
    tail: &[u8],
    tail_start: u64,
    end: usize,
    path: &Path,
) -> Result<Option<ZipDirectory>> {
    let entries = u16_at(tail, end + 10);
    let size = u32_at(tail, end + 12);
    let offset = u32_at(tail, end + 16);
    if entries == u16::MAX || size == u32::MAX || offset == u32::MAX {
        return Ok(None);
    }
    if u16_at(tail, end + 4) != 0 || u16_at(tail, end + 6) != 0 || u16_at(tail, end + 8) != entries
    {
        return Err(zip_layout_error(path, "multi-disk archive"));
    }
    if u64::from(offset) + u64::from(size) != tail_start + end as u64 {
        return Err(zip_layout_error(
            path,
            "central directory does not end at its end record",
        ));
    }
    Ok(Some(ZipDirectory {
        entries,
        size,
        offset,
    }))
}

/// Rewrites central directory timestamps to the ZIP epoch and collects local header offsets.
fn normalize_central_directory(
    directory: &mut [u8],
    entries: u16,
    path: &Path,
) -> Result<Option<Vec<u64>>> {
    let mut locals = Vec::with_capacity(usize::from(entries));
    let mut at = 0;
    for _ in 0..entries {
        if directory.len() < at + ZIP_ENTRY_LENGTH || directory[at..at + 4] != *b"PK\x01\x02" {
            return Err(zip_layout_error(path, "truncated central directory entry"));
        }
        let local = u32_at(directory, at + 42);
        if local == u32::MAX {
            return Ok(None);
        }
        directory[at + 12..at + 16].copy_from_slice(&ZIP_EPOCH);
        locals.push(u64::from(local));
        at += ZIP_ENTRY_LENGTH
            + usize::from(u16_at(directory, at + 28))
            + usize::from(u16_at(directory, at + 30))
            + usize::from(u16_at(directory, at + 32));
    }
    if at != directory.len() {
        return Err(zip_layout_error(
            path,
            "central directory size disagrees with its entries",
        ));
    }
    Ok(Some(locals))
}

/// Verifies that every central directory entry points to a valid local file header.
fn verify_local_headers(
    file: &mut fs::File,
    locals: &[u64],
    directory_offset: u32,
    path: &Path,
) -> Result<()> {
    for &local in locals {
        let mut signature = [0; 4];
        if local + 30 > u64::from(directory_offset) {
            return Err(zip_layout_error(
                path,
                "local header outside the archive data",
            ));
        }
        file.seek(SeekFrom::Start(local))?;
        file.read_exact(&mut signature)?;
        if signature != *b"PK\x03\x04" {
            return Err(zip_layout_error(
                path,
                "central directory names a missing local header",
            ));
        }
    }
    Ok(())
}

/// Writes the ZIP epoch timestamp to every local file header and updates the central directory.
fn write_normalized_timestamps(
    file: &mut fs::File,
    locals: &[u64],
    directory_offset: u32,
    directory: &[u8],
) -> Result<()> {
    for &local in locals {
        file.seek(SeekFrom::Start(local + 10))?;
        file.write_all(&ZIP_EPOCH)?;
    }
    file.seek(SeekFrom::Start(u64::from(directory_offset)))?;
    file.write_all(directory)?;
    Ok(())
}

pub(super) fn extension(format: OutputFormat) -> Result<&'static str> {
    Ok(match format {
        OutputFormat::Blend => "blend",
        OutputFormat::Glb => "glb",
        OutputFormat::Gltf => "gltf",
        OutputFormat::Obj => "obj",
        OutputFormat::Ply => "ply",
        OutputFormat::Stl => "stl",
        OutputFormat::Abc => "abc",
        OutputFormat::Fbx => "fbx",
        OutputFormat::Usd => "usd",
        OutputFormat::Usda => "usda",
        OutputFormat::Usdc => "usdc",
        OutputFormat::Usdz => "usdz",
        OutputFormat::Sdf => "sdf",
        _ => {
            return Err(Error::Unsupported(format!(
                "BlenderGenerator does not support output format {format:?}"
            )));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a stored ZIP archive whose entries carry the MS-DOS timestamp `stamp`.
    fn stored_zip(entries: &[(&str, &[u8])], stamp: [u8; 4], comment: &[u8]) -> Vec<u8> {
        let mut archive = Vec::new();
        let mut directory = Vec::new();
        for (name, data) in entries {
            let offset = u32::try_from(archive.len()).expect("small archive");
            let size = u32::try_from(data.len())
                .expect("small entry")
                .to_le_bytes();
            let name_length = u16::try_from(name.len()).expect("short name").to_le_bytes();
            archive.extend_from_slice(b"PK\x03\x04\x14\x00\x00\x00\x00\x00");
            archive.extend_from_slice(&stamp);
            archive.extend_from_slice(&[0; 4]);
            archive.extend_from_slice(&size);
            archive.extend_from_slice(&size);
            archive.extend_from_slice(&name_length);
            archive.extend_from_slice(&[0; 2]);
            archive.extend_from_slice(name.as_bytes());
            archive.extend_from_slice(data);
            directory.extend_from_slice(b"PK\x01\x02\x14\x00\x14\x00\x00\x00\x00\x00");
            directory.extend_from_slice(&stamp);
            directory.extend_from_slice(&[0; 4]);
            directory.extend_from_slice(&size);
            directory.extend_from_slice(&size);
            directory.extend_from_slice(&name_length);
            directory.extend_from_slice(&[0; 12]);
            directory.extend_from_slice(&offset.to_le_bytes());
            directory.extend_from_slice(name.as_bytes());
        }
        let directory_offset = u32::try_from(archive.len()).expect("small archive");
        let count = u16::try_from(entries.len())
            .expect("few entries")
            .to_le_bytes();
        archive.extend_from_slice(&directory);
        archive.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
        archive.extend_from_slice(&count);
        archive.extend_from_slice(&count);
        archive.extend_from_slice(
            &u32::try_from(directory.len())
                .expect("small directory")
                .to_le_bytes(),
        );
        archive.extend_from_slice(&directory_offset.to_le_bytes());
        archive.extend_from_slice(
            &u16::try_from(comment.len())
                .expect("short comment")
                .to_le_bytes(),
        );
        archive.extend_from_slice(comment);
        archive
    }

    #[test]
    fn usdz_timestamps_normalize_to_the_zip_epoch_and_nothing_else_changes() {
        let root = tempfile::tempdir().expect("temporary directory");
        let entries: [(&str, &[u8]); 2] = [("a.usdc", b"PXR-USDC"), ("textures/b.png", b"png")];
        let path = root.path().join("asset.usdz");
        for comment in [&b""[..], b"PK\x05\x06 in a comment"] {
            fs::write(
                &path,
                stored_zip(&entries, [0x9a, 0x5d, 0x5c, 0x5b], comment),
            )
            .expect("write archive");
            normalize_zip_timestamps(&path).expect("normalize archive");
            assert_eq!(
                fs::read(&path).expect("read archive"),
                stored_zip(&entries, ZIP_EPOCH, comment)
            );
        }
    }

    #[test]
    fn usdz_timestamp_normalization_leaves_zip64_and_rejects_broken_layouts() {
        let root = tempfile::tempdir().expect("temporary directory");
        let path = root.path().join("asset.usdz");
        let archive = stored_zip(&[("a.usdc", b"PXR-USDC")], [1, 2, 3, 4], b"");
        let end = archive.len() - ZIP_END_LENGTH;

        let mut zip64 = archive.clone();
        zip64[end + 16..end + 20].copy_from_slice(&u32::MAX.to_le_bytes());
        fs::write(&path, &zip64).expect("write archive");
        normalize_zip_timestamps(&path).expect("ZIP64 archive is left unchanged");
        assert_eq!(fs::read(&path).expect("read archive"), zip64);

        let mut misplaced = archive.clone();
        misplaced[end + 16] += 1;
        let mut missing_local = archive.clone();
        missing_local[0] = b'X';
        for (broken, reason) in [
            (archive[..end].to_vec(), "no end of central directory"),
            (misplaced, "does not end at its end record"),
            (missing_local, "missing local header"),
        ] {
            fs::write(&path, &broken).expect("write archive");
            let error = normalize_zip_timestamps(&path).expect_err("broken layout is rejected");
            assert!(error.to_string().contains(reason), "{error}");
            assert_eq!(fs::read(&path).expect("read archive"), broken);
        }
    }
}
