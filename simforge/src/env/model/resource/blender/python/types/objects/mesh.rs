use super::{bpy, *};
use crate::{error::Result, macros::*};
use derive_more::{Deref, DerefMut};
use pyo3::{PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper for <https://docs.blender.org/api/latest/bpy.types.Mesh.html#bpy.types.Mesh>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct Mesh(PyObject);

impl ID for Mesh {}

impl Mesh {
    pub fn from_name(name: &str) -> Result<Self> {
        Python::with_gil(|py| Ok(bpy::data::with_gil::meshes(py)?.get(py, name)?.into()))
    }

    pub fn try_from_active() -> Result<Self> {
        Object::from_active()?.try_into()
    }

    pub fn new(name: &str) -> Result<Self> {
        Ok(bpy::types::BlendDataMeshes::new(name)?.into())
    }

    pub fn from_data(
        py: Python,
        name: &str,
        vertices: Vec<[f32; 3]>,
        edges: Vec<[usize; 2]>,
        faces: Vec<Vec<usize>>,
    ) -> Result<Self> {
        let mut mesh = Self(bpy::types::BlendDataMeshes::with_gil::new(py, name)?.into());
        mesh.from_pydata(py, vertices, edges, faces)?;
        if mesh.validate(py, false, true)? {
            Ok(mesh)
        } else {
            Err(SimforgeError::ValueError(format!(
                "Mesh '{name}' cannot be created from the provided data",
            )))
        }
    }

    bind_python! {
        { self.animation_data => pub animation_data(&self, py: Python) -> Result<&PyAny> }
        { self.attributes => pub attributes(&self, py: Python) -> Result<Collection> }
        { self.auto_smooth_angle => pub auto_smooth_angle(&self, py: Python) -> Result<f32> }
        { self.auto_smooth_angle = pub set_auto_smooth_angle(&mut self, py: Python, value: f32) }
        { self.auto_texspace => pub auto_texspace(&self, py: Python) -> Result<bool> }
        { self.auto_texspace = pub set_auto_texspace(&mut self, py: Python, value: bool) }
        { self.color_attributes => pub color_attributes(&self, py: Python) -> Result<Collection> }
        { self.corner_normals => pub corner_normals(&self, py: Python) -> Result<Collection> }
        { self.cycles => pub cycles(&self, py: Python) -> Result<&PyAny> }
        { self.edge_creases => pub edge_creases(&self, py: Python) -> Result<Collection> }
        { self.edges => pub edges(&self, py: Python) -> Result<Collection> }
        { self.face_maps => pub face_maps(&self, py: Python) -> Result<Collection> }
        { self.has_bevel_weight_edge => pub has_bevel_weight_edge(&self, py: Python) -> Result<bool> }
        { self.has_bevel_weight_vertex => pub has_bevel_weight_vertex(&self, py: Python) -> Result<bool> }
        { self.has_crease_edge => pub has_crease_edge(&self, py: Python) -> Result<bool> }
        { self.has_crease_vertex => pub has_crease_vertex(&self, py: Python) -> Result<bool> }
        { self.has_custom_normals => pub has_custom_normals(&self, py: Python) -> Result<bool> }
        { self.is_editmode => pub is_editmode(&self, py: Python) -> Result<bool> }
        { self.loop_triangle_polygons => pub loop_triangle_polygons(&self, py: Python) -> Result<Collection> }
        { self.loop_triangles => pub loop_triangles(&self, py: Python) -> Result<Collection> }
        { self.loops => pub loops(&self, py: Python) -> Result<Collection> }
        { self.materials => pub materials(&self, py: Python) -> Result<Collection> }
        { self.polygon_layers_float => pub polygon_layers_float(&self, py: Python) -> Result<Collection> }
        { self.polygon_layers_int => pub polygon_layers_int(&self, py: Python) -> Result<Collection> }
        { self.polygon_layers_string => pub polygon_layers_string(&self, py: Python) -> Result<Collection> }
        { self.polygon_normals => pub polygon_normals(&self, py: Python) -> Result<Collection> }
        { self.polygons => pub polygons(&self, py: Python) -> Result<Collection> }
        { self.remesh_mode => pub remesh_mode(&self, py: Python) -> Result<String> }
        { self.remesh_mode = pub set_remesh_mode(&mut self, py: Python, value: &str) }
        { self.remesh_voxel_adaptivity => pub remesh_voxel_adaptivity(&self, py: Python) -> Result<f32> }
        { self.remesh_voxel_adaptivity = pub set_remesh_voxel_adaptivity(&mut self, py: Python, value: f32) }
        { self.remesh_voxel_size => pub remesh_voxel_size(&self, py: Python) -> Result<f32> }
        { self.remesh_voxel_size = pub set_remesh_voxel_size(&mut self, py: Python, value: f32) }
        { self.sculpt_vertex_colors => pub sculpt_vertex_colors(&self, py: Python) -> Result<Collection> }
        { self.shape_keys => pub shape_keys(&self, py: Python) -> Result<&PyAny> }
        { self.skin_vertices => pub skin_vertices(&self, py: Python) -> Result<&PyAny> }
        { self.texco_mesh => pub texco_mesh(&self, py: Python) -> Result<Self> }
        { self.texco_mesh = pub set_texco_mesh(&mut self, py: Python, value: &Self) }
        { self.texspace_location => pub texspace_location(&self, py: Python) -> Result<&PyAny> }
        { self.texspace_location = pub set_texspace_location(&mut self, py: Python, value: &PyAny) }
        { self.texspace_size => pub texspace_size(&self, py: Python) -> Result<&PyAny> }
        { self.texspace_size = pub set_texspace_size(&mut self, py: Python, value: &PyAny) }
        { self.texture_mesh => pub texture_mesh(&self, py: Python) -> Result<Self> }
        { self.texture_mesh = pub set_texture_mesh(&mut self, py: Python, value: &Self) }
        { self.total_edge_sel => pub total_edge_sel(&self, py: Python) -> Result<u32> }
        { self.total_face_sel => pub total_face_sel(&self, py: Python) -> Result<u32> }
        { self.total_vert_sel => pub total_vert_sel(&self, py: Python) -> Result<u32> }
        { self.use_auto_smooth => pub use_auto_smooth(&self, py: Python) -> Result<bool> }
        { self.use_auto_smooth = pub set_use_auto_smooth(&mut self, py: Python, value: bool) }
        { self.use_auto_texspace => pub use_auto_texspace(&self, py: Python) -> Result<bool> }
        { self.use_auto_texspace = pub set_use_auto_texspace(&mut self, py: Python, value: bool) }
        { self.use_mirror_topology => pub use_mirror_topology(&self, py: Python) -> Result<bool> }
        { self.use_mirror_topology = pub set_use_mirror_topology(&mut self, py: Python, value: bool) }
        { self.use_mirror_vertex_groups => pub use_mirror_vertex_groups(&self, py: Python) -> Result<bool> }
        { self.use_mirror_vertex_groups = pub set_use_mirror_vertex_groups(&mut self, py: Python, value: bool) }
        { self.use_mirror_x => pub use_mirror_x(&self, py: Python) -> Result<bool> }
        { self.use_mirror_x = pub set_use_mirror_x(&mut self, py: Python, value: bool) }
        { self.use_mirror_y => pub use_mirror_y(&self, py: Python) -> Result<bool> }
        { self.use_mirror_y = pub set_use_mirror_y(&mut self, py: Python, value: bool) }
        { self.use_mirror_z => pub use_mirror_z(&self, py: Python) -> Result<bool> }
        { self.use_mirror_z = pub set_use_mirror_z(&mut self, py: Python, value: bool) }
        { self.use_paint_mask => pub use_paint_mask(&self, py: Python) -> Result<bool> }
        { self.use_paint_mask = pub set_use_paint_mask(&mut self, py: Python, value: bool) }
        { self.use_paint_mask_vertex => pub use_paint_mask_vertex(&self, py: Python) -> Result<bool> }
        { self.use_paint_mask_vertex = pub set_use_paint_mask_vertex(&mut self, py: Python, value: bool) }
        { self.use_remesh_fix_poles => pub use_remesh_fix_poles(&self, py: Python) -> Result<bool> }
        { self.use_remesh_fix_poles = pub set_use_remesh_fix_poles(&mut self, py: Python, value: bool) }
        { self.use_remesh_preserve_paint_mask => pub use_remesh_preserve_paint_mask(&self, py: Python) -> Result<bool> }
        { self.use_remesh_preserve_paint_mask = pub set_use_remesh_preserve_paint_mask(&mut self, py: Python, value: bool) }
        { self.use_remesh_preserve_sculpt_face_sets => pub use_remesh_preserve_sculpt_face_sets(&self, py: Python) -> Result<bool> }
        { self.use_remesh_preserve_sculpt_face_sets = pub set_use_remesh_preserve_sculpt_face_sets(&mut self, py: Python, value: bool) }
        { self.use_remesh_preserve_vertex_colors => pub use_remesh_preserve_vertex_colors(&self, py: Python) -> Result<bool> }
        { self.use_remesh_preserve_vertex_colors = pub set_use_remesh_preserve_vertex_colors(&mut self, py: Python, value: bool) }
        { self.use_remesh_preserve_volume => pub use_remesh_preserve_volume(&self, py: Python) -> Result<bool> }
        { self.use_remesh_preserve_volume = pub set_use_remesh_preserve_volume(&mut self, py: Python, value: bool) }
        { self.uv_layer_clone => pub uv_layer_clone(&self, py: Python) -> Result<&PyAny> }
        { self.uv_layer_clone = pub set_uv_layer_clone(&mut self, py: Python, value: &PyAny) }
        { self.uv_layer_clone_index => pub uv_layer_clone_index(&self, py: Python) -> Result<usize> }
        { self.uv_layer_clone_index = pub set_uv_layer_clone_index(&mut self, py: Python, value: usize) }
        { self.uv_layer_stencil => pub uv_layer_stencil(&self, py: Python) -> Result<&PyAny> }
        { self.uv_layer_stencil = pub set_uv_layer_stencil(&mut self, py: Python, value: &PyAny) }
        { self.uv_layer_stencil_index => pub uv_layer_stencil_index(&self, py: Python) -> Result<usize> }
        { self.uv_layer_stencil_index = pub set_uv_layer_stencil_index(&mut self, py: Python, value: usize) }
        { self.uv_layers => pub uv_layers(&self, py: Python) -> Result<Collection> }
        { self.vertex_colors => pub vertex_colors(&self, py: Python) -> Result<Collection> }
        { self.vertex_creases => pub vertex_creases(&self, py: Python) -> Result<Collection> }
        { self.vertex_layers_float => pub vertex_layers_float(&self, py: Python) -> Result<Collection> }
        { self.vertex_layers_int => pub vertex_layers_int(&self, py: Python) -> Result<Collection> }
        { self.vertex_layers_string => pub vertex_layers_string(&self, py: Python) -> Result<Collection> }
        { self.vertex_normals => pub vertex_normals(&self, py: Python) -> Result<Collection> }
        { self.vertex_paint_masks => pub vertex_paint_masks(&self, py: Python) -> Result<Collection> }
        { self.vertices => pub vertices(&self, py: Python) -> Result<Collection> }
        { self.edge_keys => pub edge_keys(&self, py: Python) -> Result<&PyAny> }
        { self.transform() => pub transform(&mut self, py: Python, matrix: &PyAny, shape_keys: bool) }
        { self.flip_normals() => pub flip_normals(&mut self, py: Python) }
        { self.calc_normals() => pub calc_normals(&self, py: Python) }
        { self.create_normals_split() => pub create_normals_split(&self, py: Python) }
        { self.calc_normals_split() => pub calc_normals_split(&self, py: Python) }
        { self.free_normals_split() => pub free_normals_split(&self, py: Python) }
        { self.split_faces() => pub split_faces(&self, py: Python, free_loop_normals: bool) }
        { self.calc_tangents() => pub calc_tangents(&self, py: Python, uvmap: &str) }
        { self.free_tangents() => pub free_tangents(&self, py: Python) }
        { self.calc_loop_triangles() => pub calc_loop_triangles(&self, py: Python) }
        { self.calc_smooth_groups() => pub calc_smooth_groups(&self, py: Python, use_bitflags: bool) -> Result<&PyAny> }
        { self.normals_split_custom_set() => pub normals_split_custom_set(&self, py: Python, normals: &PyAny) }
        { self.normals_split_custom_set_from_vertices() => pub normals_split_custom_set_from_vertices(&self, py: Python, normals: &PyAny) }
        { self.update() => pub update(&mut self, py: Python, calc_edges: bool, calc_edges_loose: bool) }
        { self.update_gpu_tag() => pub update_gpu_tag(&mut self, py: Python) }
        { self.unit_test_compare() => pub unit_test_compare(&self, py: Python, mesh: &Self, threshold: f32) -> Result<String> }
        { self.clear_geometry() => pub clear_geometry(&mut self, py: Python) }
        { self.validate() => pub validate(&self, py: Python, verbose: bool, clean_customdata: bool) -> Result<bool> }
        { self.validate_material_indices() => pub validate_material_indices(&self, py: Python) -> Result<bool> }
        { self.count_selected_items() => pub count_selected_items(&self, py: Python) -> Result<[usize; 3]> }
        { self.from_pydata() => from_pydata(&mut self, py: Python, vertices: Vec<[f32; 3]>, edges: Vec<[usize; 2]>, faces: Vec<Vec<usize>>) }
        { self.shade_flat() => pub shade_flat(&mut self, py: Python) }
        { self.shade_smooth() => pub shade_smooth(&mut self, py: Python) }
    }
}

impl From<PyObject> for Mesh {
    fn from(value: PyObject) -> Self {
        Self(value)
    }
}

impl From<&PyAny> for Mesh {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for Mesh {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl pyo3::ToPyObject for Mesh {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.as_ref(py).to_object(py)
    }
}

impl Display for Mesh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "Mesh({})", self.as_ref(py)))
    }
}
