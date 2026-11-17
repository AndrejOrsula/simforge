//! Checked native mesh exporters for portable `SimForge` scenes.
//!
//! The native exporters support OBJ, STL, PLY, glTF, GLB, and a static SDF
//! bundle. Their retained data differs: OBJ writes positions, supplied normals
//! and UVs plus an MTL sidecar (base color and opacity, with roughness mapped
//! to shininess; metallic is not represented); STL writes triangle positions
//! as binary `f32` plus per-face normals; PLY writes ASCII positions and faces;
//! glTF/GLB write positions, optional normals/UVs, and basic metallic-roughness
//! material factors, converting coordinates from Z-up to Y-up and positions
//! and attributes to `f32`; SDF writes `model.sdf`, `model.config`, and
//! `meshes/model.glb` as a static mesh bundle. STL and PLY omit object names,
//! materials, normals supplied by the scene, UVs, and recipe metadata. No
//! exporter promises lossless preservation of the full scene contract.
//!
//! Export calls validate the scene and output stem and bound encoded bytes and
//! cancellation. They write directly below the caller'state `output_dir`; an
//! error during writing can leave directories or partial artifacts there.
//! Callers that need failure-safe publication should export into fresh staging
//! storage and publish only after success, as the generation engine does.

use std::fmt;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use simforge_core::{
    CancellationToken, Error, Material, MeshObject, OutputFormat, ProducedArtifact, Result, Scene,
};

const GLB_JSON_CHUNK: u32 = 0x4e4f_534a;
const GLB_BIN_CHUNK: u32 = 0x004e_4942;
const DEFAULT_MAX_BYTES: u64 = 1024 * 1024 * 1024;
const WRITE_CHUNK_BYTES: usize = 8 * 1024;

/// Aggregate artifact and cancellation limits for one export operation.
///
/// `max_bytes` bounds the total encoded bytes written by one export call,
/// including sidecars. It does not limit temporary in-memory allocations or
/// guarantee atomic output. Cancellation is checked during encoding and file
/// writes; cancellation after output begins may leave partial files. This
/// options record intentionally supports functional record update from its
/// [`Default`] value so callers can override one limit while keeping the
/// default cancellation token, or vice versa.
#[derive(Clone, Debug)]
pub struct ExportOptions {
    /// Maximum cumulative encoded-byte budget shared by all files produced by
    /// one export call, including sidecars. Files from earlier calls and
    /// temporary in-memory allocations do not count toward this budget.
    pub max_bytes: u64,
    /// Shared cooperative cancellation signal checked during export. Clone
    /// this token and call [`CancellationToken::cancel`] to request cancellation
    /// while an export borrows these options. The default token is uncancelled.
    pub cancellation: CancellationToken,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_BYTES,
            cancellation: CancellationToken::new(),
        }
    }
}

struct ExportState<'options> {
    options: &'options ExportOptions,
    encoded_bytes: u64,
}

impl ExportState<'_> {
    fn check(&self) -> Result<()> {
        self.options.cancellation.check()
    }

    fn check_capacity(&self, bytes: usize) -> Result<()> {
        self.check()?;
        let next = self
            .encoded_bytes
            .checked_add(u64::try_from(bytes).map_err(|_| {
                Error::InvalidRecipe("encoded artifact byte count exceeds u64".into())
            })?)
            .ok_or_else(|| Error::InvalidRecipe("encoded artifact byte count overflow".into()))?;
        if next > self.options.max_bytes {
            return Err(Error::InvalidRecipe(format!(
                "encoded artifacts exceed export byte limit of {}",
                self.options.max_bytes
            )));
        }
        Ok(())
    }

    fn charge(&mut self, bytes: usize) -> Result<()> {
        self.check_capacity(bytes)?;
        let next = self.encoded_bytes + bytes as u64;
        self.encoded_bytes = next;
        Ok(())
    }
}

struct BudgetWriter<'state, 'options> {
    file: File,
    state: &'state mut ExportState<'options>,
    buffer: [u8; WRITE_CHUNK_BYTES],
    buffered: usize,
    error: Option<Error>,
}

impl<'state, 'options> BudgetWriter<'state, 'options> {
    fn create(path: &Path, state: &'state mut ExportState<'options>) -> Result<Self> {
        state.check()?;
        Ok(Self {
            file: File::create(path)?,
            state,
            buffer: [0; WRITE_CHUNK_BYTES],
            buffered: 0,
            error: None,
        })
    }

    fn emit(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
        let _ = fmt::write(self, args);
        self.take_error()
    }

    fn write_bytes(&mut self, mut value: &[u8]) -> Result<()> {
        while !value.is_empty() {
            self.state.check()?;
            if self.buffered == self.buffer.len() {
                self.flush_buffer()?;
            }
            let count = (self.buffer.len() - self.buffered).min(value.len());
            self.state.charge(count)?;
            self.buffer[self.buffered..self.buffered + count].copy_from_slice(&value[..count]);
            self.buffered += count;
            value = &value[count..];
        }
        Ok(())
    }

    fn take_error(&mut self) -> Result<()> {
        if let Some(error) = self.error.take() {
            Err(error)
        } else {
            self.state.check()
        }
    }

    fn flush_buffer(&mut self) -> Result<()> {
        use std::io::Write as _;

        if self.buffered != 0 {
            self.file.write_all(&self.buffer[..self.buffered])?;
            self.buffered = 0;
        }
        Ok(())
    }

    fn finish(mut self) -> Result<()> {
        self.take_error()?;
        self.flush_buffer()?;
        self.file.sync_all()?;
        self.state.check()?;
        Ok(())
    }
}

impl fmt::Write for BudgetWriter<'_, '_> {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let mut bytes = value.as_bytes();
        while !bytes.is_empty() {
            if let Err(error) = self.state.check() {
                self.error = Some(error);
                return Err(fmt::Error);
            }
            if self.buffered == self.buffer.len() {
                match self.flush_buffer() {
                    Ok(()) => {}
                    Err(error) => {
                        self.error = Some(error);
                        return Err(fmt::Error);
                    }
                }
            }
            let count = (self.buffer.len() - self.buffered).min(bytes.len());
            if let Err(error) = self.state.charge(count) {
                self.error = Some(error);
                return Err(fmt::Error);
            }
            self.buffer[self.buffered..self.buffered + count].copy_from_slice(&bytes[..count]);
            self.buffered += count;
            bytes = &bytes[count..];
        }
        Ok(())
    }
}

/// Export a scene into the requested native format.
///
/// Validates the scene, requires at least one object, and requires each object
/// to contain positions and triangles. Returned paths are relative to
/// `output_dir`; OBJ lists its MTL sidecar, glTF lists its binary buffer, and
/// SDF lists its metadata and GLB mesh. This convenience function uses default
/// byte and cancellation options. An I/O, encoding, or cancellation error can
/// leave partial files in `output_dir`; use fresh staging storage when the
/// caller needs failure-safe publication. Artifact paths are opened as
/// [`export_scene_with_options`] describes, following an existing symlink.
///
/// # Errors
///
/// Returns an error when scene validation, format support, cancellation,
/// output limits, encoding, or filesystem operations fail.
pub fn export_scene(
    scene: &Scene,
    format: OutputFormat,
    output_dir: &Path,
    stem: &str,
) -> Result<Vec<ProducedArtifact>> {
    export_scene_with_options(scene, format, output_dir, stem, &ExportOptions::default())
}

/// Export a scene while bounding aggregate encoded bytes and checking cancellation.
///
/// The output stem is restricted to ASCII letters, digits, `_`, `-`, `.`, and
/// `&` (except `.` and `..`). Unsupported native formats return an error. The
/// byte limit covers all encoded files from this call, including sidecars, but
/// is not a memory-allocation or atomicity guarantee. If a failure occurs after
/// files are created, this direct API may leave partial output in `output_dir`.
/// Files are created at predictable names like [`std::fs::File::create`] does:
/// an existing file is truncated and a symlink already at an artifact path is
/// followed, so `output_dir` must be a directory no other user can write. The
/// engine always exports into fresh private staging.
///
/// # Errors
///
/// Returns an error when scene validation, format support, cancellation,
/// output limits, encoding, or filesystem operations fail.
pub fn export_scene_with_options(
    scene: &Scene,
    format: OutputFormat,
    output_dir: &Path,
    stem: &str,
    options: &ExportOptions,
) -> Result<Vec<ProducedArtifact>> {
    let mut state = ExportState {
        options,
        encoded_bytes: 0,
    };
    state.check()?;
    validate_stem(stem)?;
    scene.validate()?;
    validate_export_geometry(scene)?;
    state.check()?;
    fs::create_dir_all(output_dir)?;

    let artifacts = export_format(scene, format, output_dir, stem, &mut state)?;
    state.check()?;
    Ok(artifacts)
}

fn export_format(
    scene: &Scene,
    format: OutputFormat,
    output_dir: &Path,
    stem: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    match format {
        OutputFormat::Obj => export_obj(scene, output_dir, stem, state),
        OutputFormat::Stl => export_stl(scene, output_dir, stem, state),
        OutputFormat::Ply => export_ply(scene, output_dir, stem, state),
        OutputFormat::Gltf => export_gltf(scene, output_dir, stem, GltfContainer::Json, state),
        OutputFormat::Glb => export_gltf(scene, output_dir, stem, GltfContainer::Binary, state),
        OutputFormat::Sdf => export_sdf(scene, output_dir, stem, state),
        unsupported => Err(Error::Unsupported(format!(
            "native exporter does not support {unsupported:?}"
        ))),
    }
}

/// Encode a scene as a binary glTF (GLB) document in memory.
///
/// The returned vector contains one complete GLB file. `options.max_bytes`
/// limits its encoded length, and cancellation is checked during geometry
/// encoding and at the return boundary. The limit bounds the returned bytes;
/// it is not a peak-allocation or process-memory bound because geometry,
/// document metadata, and the final vector may coexist during encoding.
///
/// # Errors
///
/// Returns an error when scene validation, cancellation, output limits, or
/// encoding fails.
pub fn encode_glb(scene: &Scene, options: &ExportOptions) -> Result<Vec<u8>> {
    let mut state = ExportState {
        options,
        encoded_bytes: 0,
    };
    state.check()?;
    scene.validate()?;
    validate_export_geometry(scene)?;
    state.check()?;
    let (data, json_bytes) = assemble_gltf(scene, &mut state, GltfContainer::Binary, "buffer.bin")?;
    state.check()?;
    encode_glb_output(&json_bytes, &data.binary, options, &mut state)
}

fn encode_glb_output(
    json_bytes: &[u8],
    binary: &[u8],
    options: &ExportOptions,
    state: &mut ExportState<'_>,
) -> Result<Vec<u8>> {
    let total_length = validate_memory_glb_size(json_bytes, binary, options)?;
    state.charge(28)?;
    state.check()?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(total_length)
        .map_err(|error| Error::Backend(format!("cannot reserve in-memory GLB output: {error}")))?;
    encode_glb_chunks(json_bytes, binary, state, |chunk, state| {
        output.extend_from_slice(chunk);
        state.check()
    })?;
    debug_assert_eq!(output.len(), total_length, "GLB length matches its header");
    state.check()?;
    Ok(output)
}

fn validate_memory_glb_size(
    json_bytes: &[u8],
    binary: &[u8],
    options: &ExportOptions,
) -> Result<usize> {
    let total_length_u32 = glb_total_length(json_bytes.len(), binary.len())?;
    let total_length = usize::try_from(total_length_u32)
        .map_err(|_| Error::InvalidRecipe("GLB byte size exceeds usize".into()))?;
    if u64::from(total_length_u32) > options.max_bytes {
        return Err(Error::InvalidRecipe(format!(
            "encoded GLB exceeds export byte limit of {}",
            options.max_bytes
        )));
    }
    Ok(total_length)
}

fn validate_stem(stem: &str) -> Result<()> {
    if stem.is_empty()
        || stem == "."
        || stem == ".."
        || !stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'&'))
    {
        return Err(Error::InvalidRecipe(
            "export stem must contain only ASCII letters, digits, '_', '-', '.', or '&'".into(),
        ));
    }
    Ok(())
}

fn validate_export_geometry(scene: &Scene) -> Result<()> {
    if scene.objects.is_empty() {
        return Err(Error::InvalidRecipe("cannot export an empty scene".into()));
    }
    for object in &scene.objects {
        if object.mesh.positions.is_empty() || object.mesh.triangles.is_empty() {
            return Err(Error::InvalidRecipe(format!(
                "object {:?} must contain vertices and triangles",
                object.name
            )));
        }
    }
    Ok(())
}

fn checked_f32(value: f64, label: &str) -> Result<f32> {
    // glTF and STL encode f32 values. Range checks below reject overflow and
    // nonzero underflow; precision loss within the format'state f32 range is part
    // of the existing wire representation.
    #[allow(clippy::cast_possible_truncation)]
    let converted = value as f32;
    if !converted.is_finite() || (value != 0.0 && converted == 0.0) {
        return Err(Error::InvalidRecipe(format!(
            "{label} cannot be represented as finite, nonzero f32"
        )));
    }
    Ok(converted)
}

fn artifact(path: impl Into<PathBuf>, format: OutputFormat) -> ProducedArtifact {
    ProducedArtifact::new(path, format)
}

fn material_for(object: &MeshObject) -> Material {
    object.material.unwrap_or_default()
}

fn export_obj(
    scene: &Scene,
    output_dir: &Path,
    stem: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    // Wavefront MTL has no standard PBR channels; alpha and shininess are the
    // closest conventional mappings for opacity and roughness.
    let obj_name = format!("{stem}.obj");
    let mtl_name = format!("{stem}.mtl");
    let mut obj = BudgetWriter::create(&output_dir.join(&obj_name), state)?;
    obj.emit(format_args!("mtllib {stem}.mtl\n"))?;
    write_obj_objects(&mut obj, scene)?;
    obj.finish()?;

    let mut mtl = BudgetWriter::create(&output_dir.join(&mtl_name), state)?;
    write_mtl_materials(&mut mtl, scene)?;
    mtl.finish()?;
    Ok(vec![
        artifact(obj_name, OutputFormat::Obj),
        artifact(mtl_name, OutputFormat::Obj),
    ])
}

fn write_obj_objects(writer: &mut BudgetWriter<'_, '_>, scene: &Scene) -> Result<()> {
    let mut offsets = ObjOffsets::default();
    for (object_index, object) in scene.objects.iter().enumerate() {
        write_obj_object(writer, object, object_index, &mut offsets)?;
    }
    Ok(())
}

fn write_mtl_materials(writer: &mut BudgetWriter<'_, '_>, scene: &Scene) -> Result<()> {
    for (object_index, object) in scene.objects.iter().enumerate() {
        write_mtl_material(writer, object, object_index)?;
    }
    Ok(())
}

struct ObjOffsets {
    vertex: usize,
    normal: usize,
    uv: usize,
}

impl Default for ObjOffsets {
    fn default() -> Self {
        Self {
            vertex: 1,
            normal: 1,
            uv: 1,
        }
    }
}

fn write_obj_object(
    writer: &mut BudgetWriter<'_, '_>,
    object: &MeshObject,
    object_index: usize,
    offsets: &mut ObjOffsets,
) -> Result<()> {
    let material_name = format!("material_{object_index}");
    writer.emit(format_args!("\no "))?;
    for character in object.name.chars() {
        writer.emit(format_args!("{}", obj_name_character(character)))?;
    }
    writer.emit(format_args!("\nusemtl {material_name}\n"))?;
    write_obj_attributes(writer, object)?;
    write_obj_faces(
        writer,
        object,
        offsets,
        !object.mesh.uvs.is_empty(),
        !object.mesh.normals.is_empty(),
    )?;
    offsets.vertex += object.mesh.positions.len();
    if !object.mesh.normals.is_empty() {
        offsets.normal += object.mesh.normals.len();
    }
    if !object.mesh.uvs.is_empty() {
        offsets.uv += object.mesh.uvs.len();
    }
    Ok(())
}

fn write_obj_attributes(writer: &mut BudgetWriter<'_, '_>, object: &MeshObject) -> Result<()> {
    for position in &object.mesh.positions {
        writer.emit(format_args!(
            "v {} {} {}\n",
            position[0], position[1], position[2]
        ))?;
    }
    let normals = (!object.mesh.normals.is_empty()).then_some(&object.mesh.normals);
    let uvs = (!object.mesh.uvs.is_empty()).then_some(&object.mesh.uvs);
    if let Some(uvs) = uvs {
        for uv in uvs {
            writer.emit(format_args!("vt {} {}\n", uv[0], uv[1]))?;
        }
    }
    if let Some(normals) = normals {
        for normal in normals {
            writer.emit(format_args!(
                "vn {} {} {}\n",
                normal[0], normal[1], normal[2]
            ))?;
        }
    }
    Ok(())
}

fn write_obj_faces(
    writer: &mut BudgetWriter<'_, '_>,
    object: &MeshObject,
    offsets: &ObjOffsets,
    has_uvs: bool,
    has_normals: bool,
) -> Result<()> {
    for triangle in &object.mesh.triangles {
        writer.emit(format_args!("f"))?;
        for &index in triangle {
            write_obj_face_index(writer, index, offsets, has_uvs, has_normals)?;
        }
        writer.emit(format_args!("\n"))?;
    }
    Ok(())
}

fn obj_name_character(character: char) -> char {
    if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
        character
    } else {
        '_'
    }
}

fn write_obj_face_index(
    writer: &mut BudgetWriter<'_, '_>,
    index: u32,
    offsets: &ObjOffsets,
    has_uvs: bool,
    has_normals: bool,
) -> Result<()> {
    let vertex = offsets.vertex + index as usize;
    match (has_uvs, has_normals) {
        (true, true) => writer.emit(format_args!(
            " {vertex}/{}/{}",
            offsets.uv + index as usize,
            offsets.normal + index as usize
        )),
        (true, false) => writer.emit(format_args!(" {vertex}/{}", offsets.uv + index as usize)),
        (false, true) => writer.emit(format_args!(
            " {vertex}//{}",
            offsets.normal + index as usize
        )),
        (false, false) => writer.emit(format_args!(" {vertex}")),
    }
}

fn write_mtl_material(
    writer: &mut BudgetWriter<'_, '_>,
    object: &MeshObject,
    object_index: usize,
) -> Result<()> {
    let material_name = format!("material_{object_index}");
    let material = material_for(object);
    writer.emit(format_args!(
        "newmtl {material_name}\nKd {} {} {}\nd {}\nNs {}\n\n",
        material.base_color[0],
        material.base_color[1],
        material.base_color[2],
        material.base_color[3],
        (1.0 - material.roughness) * 1000.0
    ))
}

fn export_stl(
    scene: &Scene,
    output_dir: &Path,
    stem: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    let (triangle_count, byte_count) = stl_sizes(scene)?;
    state.check_capacity(byte_count)?;
    let mut writer = BudgetWriter::create(&output_dir.join(format!("{stem}.stl")), state)?;
    write_stl_header(&mut writer, stem)?;
    writer.write_bytes(&triangle_count.to_le_bytes())?;
    write_stl_triangles(&mut writer, scene)?;
    writer.finish()?;
    let name = format!("{stem}.stl");
    Ok(vec![artifact(name, OutputFormat::Stl)])
}

fn stl_sizes(scene: &Scene) -> Result<(u32, usize)> {
    let triangle_count = scene.objects.iter().try_fold(0_usize, |count, object| {
        count
            .checked_add(object.mesh.triangles.len())
            .ok_or_else(|| Error::InvalidRecipe("STL triangle count overflow".into()))
    })?;
    let triangle_count = u32::try_from(triangle_count)
        .map_err(|_| Error::InvalidRecipe("STL triangle count exceeds u32".into()))?;
    let byte_count = 84_usize
        .checked_add(
            (triangle_count as usize)
                .checked_mul(50)
                .ok_or_else(|| Error::InvalidRecipe("STL byte size overflow".into()))?,
        )
        .ok_or_else(|| Error::InvalidRecipe("STL byte size overflow".into()))?;
    Ok((triangle_count, byte_count))
}

fn write_stl_triangles(writer: &mut BudgetWriter<'_, '_>, scene: &Scene) -> Result<()> {
    for object in &scene.objects {
        for triangle in &object.mesh.triangles {
            let a = object.mesh.positions[triangle[0] as usize];
            let b = object.mesh.positions[triangle[1] as usize];
            let c = object.mesh.positions[triangle[2] as usize];
            write_stl_triangle(writer, a, b, c)?;
        }
    }
    Ok(())
}

fn write_stl_header(writer: &mut BudgetWriter<'_, '_>, stem: &str) -> Result<()> {
    let mut header = [0_u8; 80];
    let label = format!("SimForge {stem}");
    header[..label.len().min(80)].copy_from_slice(&label.as_bytes()[..label.len().min(80)]);
    writer.write_bytes(&header)
}

fn write_stl_triangle(
    writer: &mut BudgetWriter<'_, '_>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
) -> Result<()> {
    for component in face_normal(a, b, c) {
        writer.write_bytes(&checked_f32(component, "STL normal")?.to_le_bytes())?;
    }
    for point in [a, b, c] {
        for component in point {
            writer.write_bytes(&checked_f32(component, "STL position")?.to_le_bytes())?;
        }
    }
    writer.write_bytes(&0_u16.to_le_bytes())
}

#[allow(clippy::many_single_char_names)] // a, b, c and u, v are standard triangle-vector notation.
fn face_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = cross.iter().map(|x| x * x).sum::<f64>().sqrt();
    if length > 0.0 && length.is_finite() {
        cross.map(|x| x / length)
    } else {
        [0.0; 3]
    }
}

fn export_ply(
    scene: &Scene,
    output_dir: &Path,
    stem: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    let metrics = scene.metrics()?;
    let name = format!("{stem}.ply");
    let mut writer = BudgetWriter::create(&output_dir.join(&name), state)?;
    writer.emit(format_args!(
        "ply\nformat ascii 1.0\nelement vertex {}\nproperty double x\nproperty double y\nproperty double z\nelement face {}\nproperty list uchar uint vertex_indices\nend_header\n",
        metrics.vertices, metrics.triangles
    ))?;
    write_ply_positions(&mut writer, scene)?;
    write_ply_faces(&mut writer, scene)?;
    writer.finish()?;
    Ok(vec![artifact(name, OutputFormat::Ply)])
}

fn write_ply_positions(writer: &mut BudgetWriter<'_, '_>, scene: &Scene) -> Result<()> {
    for object in &scene.objects {
        for position in &object.mesh.positions {
            writer.emit(format_args!(
                "{} {} {}\n",
                position[0], position[1], position[2]
            ))?;
        }
    }
    Ok(())
}

fn write_ply_faces(writer: &mut BudgetWriter<'_, '_>, scene: &Scene) -> Result<()> {
    let mut offset = 0_u32;
    for object in &scene.objects {
        for [a, b, c] in &object.mesh.triangles {
            write_ply_face(writer, [a, b, c], offset)?;
        }
        offset = offset
            .checked_add(
                u32::try_from(object.mesh.positions.len())
                    .map_err(|_| Error::InvalidRecipe("PLY vertex count exceeds u32".into()))?,
            )
            .ok_or_else(|| Error::InvalidRecipe("PLY vertex index overflow".into()))?;
    }
    Ok(())
}

fn write_ply_face(
    writer: &mut BudgetWriter<'_, '_>,
    [a, b, c]: [&u32; 3],
    offset: u32,
) -> Result<()> {
    let indices = [
        offset.checked_add(*a),
        offset.checked_add(*b),
        offset.checked_add(*c),
    ];
    let [Some(a), Some(b), Some(c)] = indices else {
        return Err(Error::InvalidRecipe("PLY vertex index overflow".into()));
    };
    writer.emit(format_args!("3 {a} {b} {c}\n"))
}

#[derive(Default)]
struct GltfData {
    binary: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    meshes: Vec<Value>,
    nodes: Vec<Value>,
    materials: Vec<Value>,
}

impl GltfData {
    fn with_binary_capacity(capacity: usize) -> Result<Self> {
        let mut binary = Vec::new();
        binary.try_reserve_exact(capacity).map_err(|error| {
            Error::Backend(format!("cannot reserve glTF binary buffer: {error}"))
        })?;
        Ok(Self {
            binary,
            ..Self::default()
        })
    }

    fn begin_view(&self) -> usize {
        debug_assert!(
            self.binary.len().is_multiple_of(4),
            "glTF buffer views start 4-byte aligned"
        );
        self.binary.len()
    }

    fn finish_view(&mut self, offset: usize, target: u32) -> usize {
        self.views.push(json!({
            "buffer": 0, "byteOffset": offset, "byteLength": self.binary.len() - offset, "target": target
        }));
        self.views.len() - 1
    }

    /// Append one little-endian scalar: an `f32` component or a `u32` index.
    fn append_le_bytes(&mut self, bytes: [u8; 4], state: &ExportState<'_>) -> Result<()> {
        state.check()?;
        self.binary.extend_from_slice(&bytes);
        Ok(())
    }

    fn append_accessor(
        &mut self,
        view: usize,
        component_type: u32,
        count: usize,
        kind: &str,
        min: Option<Value>,
        max: Option<Value>,
    ) -> usize {
        let mut accessor = json!({
            "bufferView": view, "componentType": component_type,
            "count": count, "type": kind
        });
        if let Some(min) = min {
            accessor["min"] = min;
        }
        if let Some(max) = max {
            accessor["max"] = max;
        }
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }
}

fn gltf_binary_size(scene: &Scene) -> Result<usize> {
    let mut size = 0_usize;
    for object in &scene.objects {
        let object_size = object
            .mesh
            .positions
            .len()
            .checked_mul(12)
            .and_then(|bytes| bytes.checked_add(object.mesh.normals.len().checked_mul(12)?))
            .and_then(|bytes| bytes.checked_add(object.mesh.uvs.len().checked_mul(8)?))
            .and_then(|bytes| bytes.checked_add(object.mesh.triangles.len().checked_mul(12)?))
            .ok_or_else(|| Error::InvalidRecipe("glTF binary size overflow".into()))?;
        size = size
            .checked_add(object_size)
            .ok_or_else(|| Error::InvalidRecipe("glTF binary size overflow".into()))?;
    }
    Ok(size)
}

struct GltfVec3Data {
    view: usize,
    min: [f32; 3],
    max: [f32; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GltfContainer {
    Json,
    Binary,
}

fn append_f32_vec3(
    data: &mut GltfData,
    values: &[[f64; 3]],
    state: &ExportState<'_>,
) -> Result<GltfVec3Data> {
    let offset = data.begin_view();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for value in values {
        let converted = [value[0], value[2], -value[1]];
        for axis in 0..3 {
            let component = checked_f32(converted[axis], "glTF vector")?;
            min[axis] = min[axis].min(component);
            max[axis] = max[axis].max(component);
            data.append_le_bytes(component.to_le_bytes(), state)?;
        }
    }
    let view = data.finish_view(offset, 34962);
    Ok(GltfVec3Data { view, min, max })
}

// Keep each object'state accessors, material, mesh and node assembly together so
// their indices and references stay coordinated.
#[allow(clippy::too_many_lines)]
fn export_gltf(
    scene: &Scene,
    output_dir: &Path,
    stem: &str,
    container: GltfContainer,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    let buffer_name = format!("{stem}.bin");
    let json_name = format!("{stem}.gltf");
    let (data, json_bytes) = assemble_gltf(scene, state, container, &buffer_name)?;
    if container == GltfContainer::Binary {
        write_glb_file(output_dir, stem, &data.binary, &json_bytes, state)
    } else {
        write_gltf_files(
            output_dir,
            &json_name,
            &buffer_name,
            &data.binary,
            &json_bytes,
            state,
        )
    }
}

fn write_glb_file(
    output_dir: &Path,
    stem: &str,
    binary: &[u8],
    json_bytes: &[u8],
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    state.charge(28)?;
    glb_total_length(json_bytes.len(), binary.len())?;
    let name = format!("{stem}.glb");
    let mut file = File::create(output_dir.join(&name))?;
    encode_glb_chunks(json_bytes, binary, state, |chunk, state| {
        write_checked(&mut file, chunk, state)
    })?;
    file.sync_all()?;
    Ok(vec![artifact(name, OutputFormat::Glb)])
}

fn write_gltf_files(
    output_dir: &Path,
    json_name: &str,
    buffer_name: &str,
    binary: &[u8],
    json_bytes: &[u8],
    state: &ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    let mut bin = File::create(output_dir.join(buffer_name))?;
    write_checked(&mut bin, binary, state)?;
    bin.sync_all()?;
    let mut json_file = File::create(output_dir.join(json_name))?;
    write_checked(&mut json_file, json_bytes, state)?;
    json_file.sync_all()?;
    Ok(vec![
        artifact(json_name, OutputFormat::Gltf),
        artifact(buffer_name, OutputFormat::Gltf),
    ])
}

fn assemble_gltf(
    scene: &Scene,
    state: &mut ExportState<'_>,
    container: GltfContainer,
    buffer_name: &str,
) -> Result<(GltfData, Vec<u8>)> {
    let data = assemble_gltf_binary(scene, state)?;
    let json_bytes = serialize_gltf_document(scene, &data, state, container, buffer_name)?;
    Ok((data, json_bytes))
}

fn assemble_gltf_binary(scene: &Scene, state: &mut ExportState<'_>) -> Result<GltfData> {
    let binary_size = gltf_binary_size(scene)?;
    state.charge(binary_size)?;
    let mut data = GltfData::with_binary_capacity(binary_size)?;
    for (object_index, object) in scene.objects.iter().enumerate() {
        append_gltf_object(&mut data, object, object_index, state)?;
    }
    debug_assert_eq!(
        data.binary.len(),
        binary_size,
        "binary buffer matches its precomputed size"
    );
    Ok(data)
}

fn serialize_gltf_document(
    scene: &Scene,
    data: &GltfData,
    state: &mut ExportState<'_>,
    container: GltfContainer,
    buffer_name: &str,
) -> Result<Vec<u8>> {
    let mut document = json!({
        "asset": { "version": "2.0", "generator": "simforge_format" },
        "scene": 0,
        "scenes": [{ "nodes": (0..scene.objects.len()).collect::<Vec<_>>() }],
        "nodes": data.nodes,
        "meshes": data.meshes,
        "materials": data.materials,
        "buffers": [{ "byteLength": data.binary.len() }],
        "bufferViews": data.views,
        "accessors": data.accessors
    });
    if container == GltfContainer::Json {
        document["buffers"][0]["uri"] = json!(buffer_name);
    }
    state.check()?;
    let mut json_bytes = serde_json::to_vec(&document)?;
    state.charge(json_bytes.len())?;
    if container == GltfContainer::Binary {
        while !json_bytes.len().is_multiple_of(4) {
            state.charge(1)?;
            json_bytes.push(b' ');
        }
    }
    Ok(json_bytes)
}

fn append_gltf_object(
    data: &mut GltfData,
    object: &MeshObject,
    object_index: usize,
    state: &ExportState<'_>,
) -> Result<()> {
    let attrs = append_gltf_attributes(data, object, state)?;
    let index_accessor = append_gltf_indices(data, object, state)?;
    let material_index = append_gltf_material(data, object)?;
    let primitive = json!({ "attributes": attrs, "indices": index_accessor, "material": material_index, "mode": 4 });
    data.meshes
        .push(json!({ "name": object.name, "primitives": [primitive] }));
    data.nodes
        .push(json!({ "name": object.name, "mesh": object_index }));
    Ok(())
}

fn append_gltf_attributes(
    data: &mut GltfData,
    object: &MeshObject,
    state: &ExportState<'_>,
) -> Result<Map<String, Value>> {
    let mut attrs = Map::new();
    let positions = append_f32_vec3(data, &object.mesh.positions, state)?;
    let position_accessor = data.append_accessor(
        positions.view,
        5126,
        object.mesh.positions.len(),
        "VEC3",
        Some(json!(positions.min)),
        Some(json!(positions.max)),
    );
    attrs.insert("POSITION".into(), json!(position_accessor));
    if !object.mesh.normals.is_empty() {
        let normals = append_f32_vec3(data, &object.mesh.normals, state)?;
        let accessor = data.append_accessor(
            normals.view,
            5126,
            object.mesh.normals.len(),
            "VEC3",
            None,
            None,
        );
        attrs.insert("NORMAL".into(), json!(accessor));
    }
    if !object.mesh.uvs.is_empty() {
        let offset = data.begin_view();
        for uv in &object.mesh.uvs {
            for component in uv {
                data.append_le_bytes(checked_f32(*component, "glTF UV")?.to_le_bytes(), state)?;
            }
        }
        let view = data.finish_view(offset, 34962);
        let accessor = data.append_accessor(view, 5126, object.mesh.uvs.len(), "VEC2", None, None);
        attrs.insert("TEXCOORD_0".into(), json!(accessor));
    }
    Ok(attrs)
}

fn append_gltf_indices(
    data: &mut GltfData,
    object: &MeshObject,
    state: &ExportState<'_>,
) -> Result<usize> {
    let offset = data.begin_view();
    for triangle in &object.mesh.triangles {
        for &index in triangle {
            data.append_le_bytes(index.to_le_bytes(), state)?;
        }
    }
    let view = data.finish_view(offset, 34963);
    Ok(data.append_accessor(
        view,
        5125,
        object.mesh.triangles.len() * 3,
        "SCALAR",
        None,
        None,
    ))
}

fn append_gltf_material(data: &mut GltfData, object: &MeshObject) -> Result<usize> {
    let material = material_for(object);
    let material_index = data.materials.len();
    let base = material
        .base_color
        .map(|v| checked_f32(v, "material"))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut gltf_material = json!({
        "pbrMetallicRoughness": {
            "baseColorFactor": base,
            "metallicFactor": checked_f32(material.metallic, "metallic")?,
            "roughnessFactor": checked_f32(material.roughness, "roughness")?
        },
        "name": object.name,
        "doubleSided": false
    });
    if material.base_color[3] < 1.0 {
        gltf_material["alphaMode"] = json!("BLEND");
    }
    data.materials.push(gltf_material);
    Ok(material_index)
}

fn glb_total_length(json_len: usize, binary_len: usize) -> Result<u32> {
    let total_length = 12_usize
        .checked_add(8)
        .and_then(|n| n.checked_add(json_len))
        .and_then(|n| n.checked_add(8))
        .and_then(|n| n.checked_add(binary_len))
        .ok_or_else(|| Error::InvalidRecipe("GLB byte size overflow".into()))?;
    u32::try_from(total_length).map_err(|_| Error::InvalidRecipe("GLB exceeds 4 GiB".into()))
}

fn encode_glb_chunks(
    json_bytes: &[u8],
    binary: &[u8],
    state: &ExportState<'_>,
    mut write: impl FnMut(&[u8], &ExportState<'_>) -> Result<()>,
) -> Result<()> {
    let json_chunk_len = u32::try_from(json_bytes.len())
        .map_err(|_| Error::InvalidRecipe("GLB JSON chunk exceeds u32".into()))?;
    let binary_chunk_len = u32::try_from(binary.len())
        .map_err(|_| Error::InvalidRecipe("GLB binary chunk exceeds u32".into()))?;
    let total_length = glb_total_length(json_bytes.len(), binary.len())?;
    let version_bytes = 2_u32.to_le_bytes();
    let total_length_bytes = total_length.to_le_bytes();
    let json_length_bytes = json_chunk_len.to_le_bytes();
    let json_type_bytes = GLB_JSON_CHUNK.to_le_bytes();
    let binary_length_bytes = binary_chunk_len.to_le_bytes();
    let binary_type_bytes = GLB_BIN_CHUNK.to_le_bytes();
    for section in [
        b"glTF".as_slice(),
        version_bytes.as_slice(),
        total_length_bytes.as_slice(),
        json_length_bytes.as_slice(),
        json_type_bytes.as_slice(),
        json_bytes,
        binary_length_bytes.as_slice(),
        binary_type_bytes.as_slice(),
        binary,
    ] {
        for chunk in section.chunks(WRITE_CHUNK_BYTES) {
            state.check()?;
            write(chunk, state)?;
        }
    }
    state.check()
}

fn write_checked(file: &mut File, bytes: &[u8], state: &ExportState<'_>) -> Result<()> {
    use std::io::Write as _;

    for chunk in bytes.chunks(WRITE_CHUNK_BYTES) {
        state.check()?;
        file.write_all(chunk)?;
    }
    Ok(())
}

/// Write SDF 1.9 metadata for a mesh file already present under `output_dir`.
///
/// `mesh_uri` must name an existing regular file through safe relative path
/// components, without symlinks; for example `meshes/model.glb`. This helper
/// writes `model.sdf` and `model.config` and returns only those two artifacts.
/// The byte limit covers these XML files, so callers include the already
/// written mesh in their overall artifact budget. As with other direct export
/// calls, a write failure may leave partial metadata files.
///
/// # Errors
///
/// Returns an error when the model name or mesh URI is invalid, the referenced
/// mesh is missing or unsafe, cancellation occurs, the byte limit is exceeded,
/// or encoding/filesystem operations fail.
pub fn write_sdf_metadata(
    output_dir: &Path,
    model_name: &str,
    mesh_uri: &str,
    options: &ExportOptions,
) -> Result<Vec<ProducedArtifact>> {
    let mut state = ExportState {
        options,
        encoded_bytes: 0,
    };
    state.check()?;
    validate_stem(model_name)?;
    validate_mesh_uri(output_dir, mesh_uri, &state)?;
    write_sdf_metadata_with_state(output_dir, model_name, mesh_uri, &mut state)
}

fn validate_mesh_uri(output_dir: &Path, mesh_uri: &str, state: &ExportState<'_>) -> Result<()> {
    if mesh_uri.is_empty() || mesh_uri.starts_with('/') || mesh_uri.ends_with('/') {
        return Err(Error::InvalidRecipe(
            "SDF mesh URI must be a nonempty relative path".into(),
        ));
    }
    let mut path = output_dir.to_path_buf();
    let mut components = mesh_uri.split('/').peekable();
    while let Some(component) = components.next() {
        validate_mesh_uri_component(&mut path, component, components.peek().is_none(), state)?;
    }
    Ok(())
}

fn validate_mesh_uri_component(
    path: &mut PathBuf,
    component: &str,
    is_last: bool,
    state: &ExportState<'_>,
) -> Result<()> {
    state.check()?;
    validate_stem(component)?;
    path.push(component);
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(Error::InvalidRecipe(
            "SDF mesh URI must not traverse symlinks".into(),
        ));
    }
    let is_expected_type = if is_last {
        metadata.file_type().is_file()
    } else {
        metadata.file_type().is_dir()
    };
    if !is_expected_type {
        return Err(Error::InvalidRecipe(
            "SDF mesh URI must reference a regular file".into(),
        ));
    }
    Ok(())
}

fn write_xml_escaped(writer: &mut BudgetWriter<'_, '_>, value: &str) -> Result<()> {
    for character in value.chars() {
        write_xml_character(writer, character)?;
    }
    Ok(())
}

fn write_xml_character(writer: &mut BudgetWriter<'_, '_>, character: char) -> Result<()> {
    let escaped = match character {
        '&' => "&amp;",
        '<' => "&lt;",
        '>' => "&gt;",
        '"' => "&quot;",
        '\'' => "&apos;",
        _ => return writer.emit(format_args!("{character}")),
    };
    writer.emit(format_args!("{escaped}"))
}

fn write_sdf_metadata_with_state(
    output_dir: &Path,
    model_name: &str,
    mesh_uri: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    write_sdf_file(output_dir, model_name, mesh_uri, state)?;
    write_model_config(output_dir, model_name, state)?;
    Ok(vec![
        artifact("model.sdf", OutputFormat::Sdf),
        artifact("model.config", OutputFormat::Sdf),
    ])
}

fn write_sdf_file(
    output_dir: &Path,
    model_name: &str,
    mesh_uri: &str,
    state: &mut ExportState<'_>,
) -> Result<()> {
    let mut sdf = BudgetWriter::create(&output_dir.join("model.sdf"), state)?;
    // Markup, then the text escaped into it; written in this order, one write per part.
    let parts = [
        (
            "<?xml version=\"1.0\"?>\n<sdf version=\"1.9\"><model name=\"",
            Some(model_name),
        ),
        ("\">\n    <link name=\"", Some(model_name)),
        (
            "\"><visual name=\"visual\"><geometry><mesh><uri>",
            Some(mesh_uri),
        ),
        ("</uri></mesh></geometry></visual>", None),
        (
            "<collision name=\"collision\"><geometry><mesh><uri>",
            Some(mesh_uri),
        ),
        (
            "</uri></mesh></geometry></collision></link>\n    <static>true</static>\n</model></sdf>\n",
            None,
        ),
    ];
    for (markup, text) in parts {
        sdf.emit(format_args!("{markup}"))?;
        if let Some(text) = text {
            write_xml_escaped(&mut sdf, text)?;
        }
    }
    sdf.finish()?;
    Ok(())
}

fn write_model_config(
    output_dir: &Path,
    model_name: &str,
    state: &mut ExportState<'_>,
) -> Result<()> {
    let mut config = BudgetWriter::create(&output_dir.join("model.config"), state)?;
    config.emit(format_args!("<?xml version=\"1.0\"?>\n<model><name>"))?;
    write_xml_escaped(&mut config, model_name)?;
    config.emit(format_args!("</name><version>1.0</version><sdf version=\"1.9\">model.sdf</sdf><author><name>SimForge</name></author><description>Generated SimForge model</description></model>\n"))?;
    config.finish()
}

fn export_sdf(
    scene: &Scene,
    output_dir: &Path,
    stem: &str,
    state: &mut ExportState<'_>,
) -> Result<Vec<ProducedArtifact>> {
    let mesh_dir = output_dir.join("meshes");
    fs::create_dir_all(&mesh_dir)?;
    export_gltf(scene, &mesh_dir, "model", GltfContainer::Binary, state)?;
    let mut artifacts = write_sdf_metadata_with_state(output_dir, stem, "meshes/model.glb", state)?;
    artifacts.push(artifact("meshes/model.glb", OutputFormat::Sdf));
    Ok(artifacts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gltf::Gltf;
    use simforge_core::Mesh;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use std::{fs, thread};
    use tempfile::TempDir;

    fn sample_scene() -> Scene {
        let mut mesh = Mesh::new(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
        );
        mesh.normals = vec![[0.0, 0.0, 1.0]; 3];
        mesh.uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let mut object = MeshObject::new("triangle & <part>", mesh);
        object.material = Some(Material {
            base_color: [0.2, 0.4, 0.6, 0.5],
            metallic: 0.25,
            roughness: 0.75,
        });
        Scene {
            objects: vec![object],
        }
    }

    fn temp() -> TempDir {
        tempfile::tempdir().expect("temporary test directory can be created")
    }

    #[test]
    fn xml_writer_escapes_all_xml_metacharacters() {
        let dir = temp();
        let options = ExportOptions::default();
        let mut state = ExportState {
            options: &options,
            encoded_bytes: 0,
        };
        let mut writer = BudgetWriter::create(&dir.path().join("escaped.xml"), &mut state)
            .expect("XML fixture writer can be created");
        write_xml_escaped(&mut writer, "&<>\"'").expect("XML metacharacters can be escaped");
        writer.finish().expect("XML fixture writer can be finished");
        assert_eq!(
            fs::read_to_string(dir.path().join("escaped.xml"))
                .expect("escaped XML fixture can be read"),
            "&amp;&lt;&gt;&quot;&apos;",
            "every XML metacharacter has its escaped spelling"
        );
    }

    #[test]
    fn budget_writer_buffers_small_binary_and_text_writes() {
        let dir = temp();
        let options = ExportOptions::default();
        let mut state = ExportState {
            options: &options,
            encoded_bytes: 0,
        };
        let path = dir.path().join("buffered.bin");
        let mut writer = BudgetWriter::create(&path, &mut state)
            .expect("buffered fixture writer can be created");

        writer
            .write_bytes(b"bin")
            .expect("small binary write should succeed");
        writer
            .write_bytes(b"ary")
            .expect("second small binary write should succeed");
        assert_eq!(writer.buffered, 6, "binary bytes stay in the write buffer");
        assert_eq!(
            fs::metadata(&path)
                .expect("binary fixture file metadata can be read")
                .len(),
            0,
            "buffered binary bytes have not reached the file"
        );

        fmt::Write::write_str(&mut writer, " ").expect("small text write should succeed");
        fmt::Write::write_str(&mut writer, "text").expect("second small text write should succeed");
        assert_eq!(writer.buffered, 11, "text bytes share the write buffer");
        assert_eq!(
            fs::metadata(&path)
                .expect("text fixture file metadata can be read")
                .len(),
            0,
            "buffered text bytes have not reached the file"
        );
        writer.finish().expect("buffered fixture can be flushed");
        assert_eq!(
            fs::read(path).expect("buffered fixture bytes can be read"),
            b"binary text",
            "finishing flushes binary and text bytes in order"
        );
    }

    fn total_bytes(path: &Path) -> u64 {
        fs::read_dir(path)
            .expect("generated artifact directory can be read")
            .map(|entry| {
                let path = entry
                    .expect("generated artifact directory entry can be read")
                    .path();
                if path.is_dir() {
                    total_bytes(&path)
                } else {
                    fs::metadata(path)
                        .expect("generated artifact metadata can be read")
                        .len()
                }
            })
            .sum()
    }

    #[test]
    fn obj_writes_mesh_and_material_sidecar() {
        let dir = temp();
        let artifacts = export_scene(&sample_scene(), OutputFormat::Obj, dir.path(), "part")
            .expect("sample OBJ export succeeds");
        assert_eq!(artifacts.len(), 2);
        let obj =
            fs::read_to_string(dir.path().join("part.obj")).expect("exported OBJ can be read");
        let mtl =
            fs::read_to_string(dir.path().join("part.mtl")).expect("exported MTL can be read");
        assert!(obj.contains("f 1/1/1 2/2/2 3/3/3"));
        assert!(obj.contains("vt 1 0\n"));
        assert!(obj.contains("mtllib part.mtl"));
        assert!(mtl.contains("Kd 0.2 0.4 0.6"));
        assert!(mtl.contains("d 0.5"));
    }

    #[test]
    fn binary_stl_uses_little_endian_count_and_winding_normal() {
        let dir = temp();
        export_scene(&sample_scene(), OutputFormat::Stl, dir.path(), "part")
            .expect("sample STL export succeeds");
        let bytes = fs::read(dir.path().join("part.stl")).expect("exported STL can be read");
        assert_eq!(bytes.len(), 134);
        assert_eq!(
            u32::from_le_bytes(bytes[80..84].try_into().expect("STL count is four bytes")),
            1
        );
        assert_eq!(
            f32::from_le_bytes(
                bytes[84..88]
                    .try_into()
                    .expect("STL normal component is four bytes")
            ),
            0.0
        );
        assert_eq!(
            f32::from_le_bytes(
                bytes[88..92]
                    .try_into()
                    .expect("STL normal component is four bytes")
            ),
            0.0
        );
        assert_eq!(
            f32::from_le_bytes(
                bytes[92..96]
                    .try_into()
                    .expect("STL normal component is four bytes")
            ),
            1.0
        );
    }

    #[test]
    fn ply_ascii_contains_exact_vertices_and_faces() {
        let dir = temp();
        export_scene(&sample_scene(), OutputFormat::Ply, dir.path(), "part")
            .expect("sample PLY export succeeds");
        let ply =
            fs::read_to_string(dir.path().join("part.ply")).expect("exported PLY can be read");
        assert!(ply.contains("element vertex 3\n"));
        assert!(ply.contains("0 1 0\n3 0 1 2\n"));
    }

    #[test]
    fn obj_and_ply_preserve_subnanometer_coordinates() {
        let dir = temp();
        let mut scene = sample_scene();
        scene.objects[0].mesh.positions = vec![[0.0; 3], [1e-12, 0.0, 0.0], [0.0, 1e-12, 0.0]];
        export_scene(&scene, OutputFormat::Obj, dir.path(), "tiny")
            .expect("tiny-coordinate OBJ export succeeds");
        export_scene(&scene, OutputFormat::Ply, dir.path(), "tiny")
            .expect("tiny-coordinate PLY export succeeds");
        let obj = fs::read_to_string(dir.path().join("tiny.obj"))
            .expect("exported tiny-coordinate OBJ can be read");
        let obj_point = obj
            .lines()
            .find(|line| line.starts_with("v 0.000000000001 "))
            .expect("exported OBJ contains the expected tiny vertex");
        let parsed_obj = obj_point
            .split_whitespace()
            .skip(1)
            .map(|v| v.parse::<f64>().expect("serialized OBJ coordinate is f64"))
            .collect::<Vec<_>>();
        assert_eq!(parsed_obj, vec![1e-12, 0.0, 0.0]);
        let ply = fs::read_to_string(dir.path().join("tiny.ply"))
            .expect("exported tiny-coordinate PLY can be read");
        let point = ply
            .lines()
            .skip_while(|line| *line != "end_header")
            .nth(2)
            .expect("exported PLY contains the expected tiny vertex");
        let parsed_ply = point
            .split_whitespace()
            .map(|v| v.parse::<f64>().expect("serialized PLY coordinate is f64"))
            .collect::<Vec<_>>();
        assert_eq!(parsed_ply, vec![1e-12, 0.0, 0.0]);
    }

    #[test]
    fn glb_has_v2_chunks_materials_and_up_axis_conversion() {
        let dir = temp();
        export_scene(&sample_scene(), OutputFormat::Glb, dir.path(), "part")
            .expect("sample GLB export succeeds");
        let bytes = fs::read(dir.path().join("part.glb")).expect("exported GLB can be read");
        assert_eq!(&bytes[..4], b"glTF");
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().expect("GLB version is four bytes")),
            2
        );
        assert_eq!(
            u32::from_le_bytes(bytes[8..12].try_into().expect("GLB length is four bytes")) as usize,
            bytes.len()
        );
        let json_len = u32::from_le_bytes(
            bytes[12..16]
                .try_into()
                .expect("GLB JSON chunk length is four bytes"),
        ) as usize;
        assert_eq!(
            u32::from_le_bytes(
                bytes[16..20]
                    .try_into()
                    .expect("GLB chunk type is four bytes")
            ),
            GLB_JSON_CHUNK
        );
        let json_doc: Value = serde_json::from_slice(&bytes[20..20 + json_len])
            .expect("exported GLB JSON chunk is valid");
        assert_eq!(json_doc["asset"]["version"], "2.0");
        assert_eq!(
            json_doc["materials"][0]["pbrMetallicRoughness"]["metallicFactor"],
            0.25
        );
        assert_eq!(
            json_doc["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"][3],
            0.5
        );
        let accessor = json_doc["accessors"][0]
            .as_object()
            .expect("first GLB accessor is a JSON object");
        assert_eq!(accessor["min"][1], 0.0);
        assert_eq!(accessor["max"][1], 0.0);
        let bin_start = 20 + json_len + 8;
        let first_pos = &bytes[bin_start..bin_start + 12];
        assert_eq!(
            f32::from_le_bytes(
                first_pos[..4]
                    .try_into()
                    .expect("GLB component is four bytes")
            ),
            0.0
        );
        assert_eq!(
            f32::from_le_bytes(
                first_pos[4..8]
                    .try_into()
                    .expect("GLB component is four bytes")
            ),
            0.0
        );
        assert_eq!(
            f32::from_le_bytes(
                first_pos[8..12]
                    .try_into()
                    .expect("GLB component is four bytes"),
            ),
            0.0
        );
        let third_pos = &bytes[bin_start + 24..bin_start + 36];
        assert_eq!(
            f32::from_le_bytes(
                third_pos[4..8]
                    .try_into()
                    .expect("GLB component is four bytes")
            ),
            0.0
        );
        assert_eq!(
            f32::from_le_bytes(
                third_pos[8..12]
                    .try_into()
                    .expect("GLB component is four bytes"),
            ),
            -1.0
        );
        let parsed = Gltf::from_slice(&bytes).expect("exported GLB is valid glTF");
        assert_eq!(parsed.document.meshes().count(), 1);
        assert_eq!(parsed.document.materials().count(), 1);
    }

    #[test]
    fn gltf_binary_buffer_is_pinned_little_endian_f32_attributes_and_u32_indices() {
        // Z-up positions and normals become Y-up `[x, z, -y]`; negating a zero
        // keeps its sign bit, so the expected bytes carry `-0.0`.
        let positions = [[0.0_f32, 0.0, -0.0], [1.0, 0.0, -0.0], [0.0, 0.0, -1.0]];
        let normals = [[0.0_f32, 1.0, -0.0]; 3];
        let uvs = [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let mut expected = Vec::new();
        for component in positions.iter().chain(&normals).flatten() {
            expected.extend_from_slice(&component.to_le_bytes());
        }
        for component in uvs.iter().flatten() {
            expected.extend_from_slice(&component.to_le_bytes());
        }
        for index in [0_u32, 1, 2] {
            expected.extend_from_slice(&index.to_le_bytes());
        }

        let glb = encode_glb(&sample_scene(), &ExportOptions::default())
            .expect("sample scene can be encoded in memory");
        let word = |at: usize| {
            u32::from_le_bytes(glb[at..at + 4].try_into().expect("GLB word is four bytes"))
        };
        let bin_header = 20 + word(12) as usize;
        assert_eq!(word(bin_header) as usize, expected.len());
        assert_eq!(word(bin_header + 4), GLB_BIN_CHUNK);
        assert_eq!(&glb[bin_header + 8..], expected.as_slice());

        let dir = temp();
        export_scene(&sample_scene(), OutputFormat::Gltf, dir.path(), "part")
            .expect("sample glTF export succeeds");
        let bin = fs::read(dir.path().join("part.bin")).expect("glTF buffer can be read");
        assert_eq!(bin, expected);
    }

    #[test]
    fn gltf_buffer_appends_check_cancellation_before_writing_bytes() {
        let options = ExportOptions::default();
        let state = ExportState {
            options: &options,
            encoded_bytes: 0,
        };
        let mut data = GltfData::default();
        data.append_le_bytes(7_u32.to_le_bytes(), &state)
            .expect("live export appends");
        assert_eq!(data.binary, [7, 0, 0, 0]);

        options.cancellation.cancel();
        assert!(matches!(
            data.append_le_bytes(9_u32.to_le_bytes(), &state),
            Err(Error::Cancelled)
        ));
        assert!(matches!(
            append_f32_vec3(&mut data, &[[1.0, 2.0, 3.0]], &state),
            Err(Error::Cancelled)
        ));
        assert_eq!(
            data.binary,
            [7, 0, 0, 0],
            "a cancelled export must not append further bytes"
        );
    }

    #[test]
    fn in_memory_glb_matches_file_encoding_and_has_same_decoded_scene() {
        let scene = sample_scene();
        let encoded = encode_glb(&scene, &ExportOptions::default())
            .expect("sample scene can be encoded in memory");
        let dir = temp();
        export_scene(&scene, OutputFormat::Glb, dir.path(), "part")
            .expect("sample scene can be encoded to a file");
        let file = fs::read(dir.path().join("part.glb")).expect("file GLB can be read");
        assert_eq!(encoded, file, "memory and file GLB bytes must be identical");

        let parsed = Gltf::from_slice(&encoded).expect("memory GLB is valid glTF");
        assert_eq!(parsed.document.meshes().count(), 1);
        assert_eq!(parsed.document.materials().count(), 1);
        assert_eq!(parsed.document.accessors().count(), 4);
    }

    #[test]
    fn in_memory_glb_accepts_exact_byte_limit_and_rejects_one_byte_less() {
        let scene = sample_scene();
        let encoded = encode_glb(&scene, &ExportOptions::default())
            .expect("sample scene can be encoded in memory");
        let exact = ExportOptions {
            max_bytes: encoded.len() as u64,
            cancellation: CancellationToken::new(),
        };
        assert_eq!(
            encode_glb(&scene, &exact).expect("exact output limit must be accepted"),
            encoded
        );
        let too_small = ExportOptions {
            max_bytes: encoded.len() as u64 - 1,
            cancellation: CancellationToken::new(),
        };
        assert!(
            encode_glb(&scene, &too_small).is_err(),
            "output one byte larger than the configured limit must be rejected"
        );
    }

    #[test]
    fn in_memory_glb_checks_cancellation_and_scene_validation() {
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let options = ExportOptions {
            max_bytes: 1024,
            cancellation: cancelled,
        };
        assert!(matches!(
            encode_glb(&sample_scene(), &options),
            Err(Error::Cancelled)
        ));

        let mut empty = sample_scene();
        empty.objects[0].mesh.triangles.clear();
        assert!(
            encode_glb(&empty, &ExportOptions::default()).is_err(),
            "memory GLB encoding must use the same nonempty geometry validation"
        );
    }

    #[test]
    fn gltf_has_relative_buffer_and_reports_both_artifacts() {
        let dir = temp();
        let artifacts = export_scene(&sample_scene(), OutputFormat::Gltf, dir.path(), "part")
            .expect("sample glTF export succeeds");
        assert_eq!(artifacts.len(), 2);
        let json_doc: Value = serde_json::from_slice(
            &fs::read(dir.path().join("part.gltf")).expect("exported glTF JSON can be read"),
        )
        .expect("exported glTF JSON is valid");
        assert_eq!(json_doc["buffers"][0]["uri"], "part.bin");
        assert_eq!(json_doc["bufferViews"][0]["byteOffset"], 0);
        assert_eq!(json_doc["bufferViews"][0]["byteLength"], 36);
        assert!(dir.path().join("part.bin").is_file());
        let parsed = Gltf::from_slice(
            &fs::read(dir.path().join("part.gltf")).expect("exported glTF JSON can be read"),
        )
        .expect("exported glTF and buffer are valid");
        assert_eq!(parsed.document.meshes().count(), 1);
        assert_eq!(parsed.document.buffers().count(), 1);
    }

    #[test]
    fn sdf_bundle_has_xml_escaped_names_and_existing_relative_mesh_reference() {
        let dir = temp();
        let artifacts = export_scene(&sample_scene(), OutputFormat::Sdf, dir.path(), "part&one")
            .expect("sample SDF bundle export succeeds");
        assert_eq!(artifacts.len(), 3);
        let sdf = fs::read_to_string(dir.path().join("model.sdf"))
            .expect("exported SDF metadata can be read");
        let config = fs::read_to_string(dir.path().join("model.config"))
            .expect("exported model config can be read");
        assert!(sdf.contains("version=\"1.9\""));
        assert!(sdf.contains("<model name=\"part&amp;one\">"));
        assert!(sdf.contains("<uri>meshes/model.glb</uri>"));
        assert!(config.contains("<sdf version=\"1.9\">model.sdf</sdf>"));
        assert!(dir.path().join("meshes/model.glb").is_file());
    }

    #[test]
    fn standalone_sdf_metadata_requires_confined_mesh_and_lists_only_written_files() {
        let dir = temp();
        fs::create_dir(dir.path().join("meshes")).expect("mesh directory can be created");
        fs::write(dir.path().join("meshes/mesh&asset.glb"), b"glb")
            .expect("fixture mesh can be written");
        let artifacts = write_sdf_metadata(
            dir.path(),
            "model&name",
            "meshes/mesh&asset.glb",
            &ExportOptions::default(),
        )
        .expect("SDF metadata accepts the existing confined mesh");
        assert_eq!(artifacts.len(), 2);
        assert!(
            artifacts
                .iter()
                .all(|item| item.path != Path::new("meshes/mesh&asset.glb"))
        );
        let sdf = fs::read_to_string(dir.path().join("model.sdf"))
            .expect("written SDF metadata can be read");
        assert!(sdf.contains("<model name=\"model&amp;name\">"));
        assert!(sdf.contains("<uri>meshes/mesh&amp;asset.glb</uri>"));
        assert!(
            write_sdf_metadata(
                dir.path(),
                "model",
                "../outside.glb",
                &ExportOptions::default(),
            )
            .is_err(),
            "SDF metadata must reject a mesh path that escapes the output directory"
        );
        assert!(
            write_sdf_metadata(
                dir.path(),
                "model",
                "meshes/missing.glb",
                &ExportOptions::default(),
            )
            .is_err(),
            "SDF metadata must reject a missing mesh file"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs as unix_fs;

            let outside = temp();
            fs::write(outside.path().join("target.glb"), b"glb")
                .expect("external fixture mesh can be written");
            unix_fs::symlink(
                outside.path().join("target.glb"),
                dir.path().join("meshes/linked.glb"),
            )
            .expect("symlink fixture can be created");
            assert!(
                write_sdf_metadata(
                    dir.path(),
                    "model",
                    "meshes/linked.glb",
                    &ExportOptions::default(),
                )
                .is_err(),
                "SDF metadata must reject a symlink that resolves outside the output directory"
            );
        }
    }

    #[test]
    fn rejects_unsafe_stems_empty_meshes_and_f32_overflow() {
        let dir = temp();
        assert!(
            export_scene(&sample_scene(), OutputFormat::Glb, dir.path(), "../escape").is_err(),
            "export must reject a stem that escapes the output directory"
        );
        let mut empty = sample_scene();
        empty.objects[0].mesh.triangles.clear();
        assert!(
            export_scene(&empty, OutputFormat::Obj, dir.path(), "empty").is_err(),
            "export must reject objects with no triangles"
        );
        let mut overflow = sample_scene();
        overflow.objects[0].mesh.positions[1][0] = f64::MAX;
        assert!(
            export_scene(&overflow, OutputFormat::Glb, dir.path(), "overflow").is_err(),
            "GLB export must reject positions outside the finite f32 range"
        );
        let mut underflow = sample_scene();
        underflow.objects[0].mesh.positions[1][0] = 1e-100;
        assert!(
            export_scene(&underflow, OutputFormat::Glb, dir.path(), "underflow").is_err(),
            "GLB export must reject nonzero positions that underflow to f32 zero"
        );
        assert!(
            export_scene(
                &sample_scene(),
                OutputFormat::Blend,
                dir.path(),
                "unsupported"
            )
            .is_err(),
            "native exporter must reject Blender-only formats"
        );
    }

    #[test]
    fn byte_limit_rejects_before_geometry_buffer_allocation_and_bounds_sidecars() {
        let dir = temp();
        let options = ExportOptions {
            max_bytes: 64,
            cancellation: CancellationToken::new(),
        };
        assert!(
            export_scene_with_options(
                &sample_scene(),
                OutputFormat::Glb,
                dir.path(),
                "too_large",
                &options
            )
            .is_err(),
            "GLB export must stop when its aggregate encoded-byte budget is too small"
        );
        assert_eq!(
            fs::read_dir(dir.path())
                .expect("empty output directory can be read")
                .count(),
            0
        );

        let baseline = temp();
        export_scene(
            &sample_scene(),
            OutputFormat::Sdf,
            baseline.path(),
            "bounded",
        )
        .expect("baseline SDF bundle export succeeds");
        let limit = total_bytes(baseline.path()) - 1;
        let constrained = temp();
        let options = ExportOptions {
            max_bytes: limit,
            cancellation: CancellationToken::new(),
        };
        assert!(
            export_scene_with_options(
                &sample_scene(),
                OutputFormat::Sdf,
                constrained.path(),
                "bounded",
                &options
            )
            .is_err(),
            "SDF export must stop when the aggregate bundle exceeds its byte budget"
        );
        assert!(
            total_bytes(constrained.path()) <= limit,
            "partial SDF output must stay within the configured aggregate byte budget"
        );
    }

    #[test]
    fn cancellation_is_checked_before_and_during_file_encoding() {
        let dir = temp();
        let pre_cancelled = CancellationToken::new();
        pre_cancelled.cancel();
        let options = ExportOptions {
            max_bytes: 1024,
            cancellation: pre_cancelled,
        };
        assert!(
            matches!(
                export_scene_with_options(
                    &sample_scene(),
                    OutputFormat::Obj,
                    dir.path(),
                    "before",
                    &options
                ),
                Err(Error::Cancelled)
            ),
            "an already-cancelled export must return before writing any files"
        );
        assert_eq!(
            fs::read_dir(dir.path())
                .expect("pre-cancelled output directory can be read")
                .count(),
            0
        );

        let token = CancellationToken::new();
        let finished = Arc::new(AtomicBool::new(false));
        let watcher_finished = Arc::clone(&finished);
        let watcher_token = token.clone();
        let target = dir.path().join("during.obj");
        let watcher = thread::spawn(move || {
            while !watcher_finished.load(Ordering::Acquire) {
                if fs::metadata(&target).is_ok_and(|metadata| metadata.len() >= 8192) {
                    watcher_token.cancel();
                    return;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        let mut scene = sample_scene();
        scene.objects[0].mesh.triangles = vec![[0, 1, 2]; 250_000];
        let options = ExportOptions {
            max_bytes: 32 * 1024 * 1024,
            cancellation: token,
        };
        let result =
            export_scene_with_options(&scene, OutputFormat::Obj, dir.path(), "during", &options);
        finished.store(true, Ordering::Release);
        watcher.join().expect("cancellation watcher thread joins");
        assert!(
            matches!(result, Err(Error::Cancelled)),
            "cancellation observed during OBJ encoding must stop the export"
        );
        let size = fs::metadata(dir.path().join("during.obj"))
            .expect("partially written OBJ metadata can be read")
            .len();
        assert!(
            (8192..options.max_bytes).contains(&size),
            "cancellation must occur after the watcher sees output and before the byte limit; got {size}"
        );
    }
}
