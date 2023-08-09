use super::{bpy, *};
use crate::{error::Result, macros::*};
use derive_more::{Deref, DerefMut};
use pyo3::{intern, PyAny, PyObject, Python};
use std::fmt::{self, Display};

/// Wrapper for <https://docs.blender.org/api/latest/bpy.types.Object.html#bpy.types.Object>
#[repr(transparent)]
#[derive(Debug, Deref, DerefMut)]
pub struct Object(PyObject);

impl ID for Object {}

impl Object {
    /// Get the object with the given name
    pub fn from_name(name: &str) -> Result<Self> {
        Python::with_gil(|py| Ok(bpy::data::with_gil::objects(py)?.get(py, name)?.into()))
    }

    /// Get the active object
    pub fn from_active() -> Result<Self> {
        bpy::context::active_object()
    }

    pub fn object_type(&self, py: Python) -> Result<ObjectType> {
        Ok(self.getattr(py, intern!(py, "type"))?.extract(py)?)
    }

    pub fn set_mode(&self, py: Python, mode: enums::ObjectMode) -> Result<()> {
        bpy::ops::object::with_gil::mode_set(py, mode, false)
    }

    bind_python! {
        { self.active_material => pub active_material(&self, py: Python) -> Result<Material> }
        { self.active_material_index => pub active_material_index(&self, py: Python) -> Result<usize> }
        { self.active_shape_key => pub active_shape_key(&self, py: Python) -> Result<&PyAny> }
        { self.active_shape_key_index => pub active_shape_key_index(&self, py: Python) -> Result<i16> }
        { self.add_rest_position_attribute => pub add_rest_position_attribute(&self, py: Python) -> Result<bool> }
        { self.animation_data => pub animation_data(&self, py: Python) -> Result<&PyAny> }
        { self.animation_visualization => pub animation_visualization(&self, py: Python) -> Result<&PyAny> }
        { self.bound_box => pub bound_box(&self, py: Python) -> Result<&PyAny> }
        { self.collision => pub collision(&self, py: Python) -> Result<&PyAny> }
        { self.color => pub color(&self, py: Python) -> Result<[f32; 4]> }
        { self.constraints => pub constraints(&self, py: Python) -> Result<&PyAny> }
        { self.cycles => pub cycles(&self, py: Python) -> Result<&PyAny> }
        { self.data => pub data(&self, py: Python) -> Result<&PyAny> }
        { self.delta_location => pub delta_location(&self, py: Python) -> Result<&PyAny> }
        { self.delta_rotation_euler => pub delta_rotation_euler(&self, py: Python) -> Result<&PyAny> }
        { self.delta_rotation_quaternion => pub delta_rotation_quaternion(&self, py: Python) -> Result<&PyAny> }
        { self.delta_scale => pub delta_scale(&self, py: Python) -> Result<&PyAny> }
        { self.dimensions => pub dimensions(&self, py: Python) -> Result<&PyAny> }
        { self.display => pub display(&self, py: Python) -> Result<&PyAny> }
        { self.display_bounds_type => pub display_bounds_type(&self, py: Python) -> Result<String> }
        { self.display_type => pub display_type(&self, py: Python) -> Result<String> }
        { self.empty_display_size => pub empty_display_size(&self, py: Python) -> Result<f32> }
        { self.empty_display_type => pub empty_display_type(&self, py: Python) -> Result<&PyAny> }
        { self.empty_image_depth => pub empty_image_depth(&self, py: Python) -> Result<String> }
        { self.empty_image_offset => pub empty_image_offset(&self, py: Python) -> Result<&PyAny> }
        { self.empty_image_side => pub empty_image_side(&self, py: Python) -> Result<String> }
        { self.face_maps => pub face_maps(&self, py: Python) -> Result<&PyAny> }
        { self.field => pub field(&self, py: Python) -> Result<&PyAny> }
        { self.grease_pencil_modifiers => pub grease_pencil_modifiers(&self, py: Python) -> Result<&PyAny> }
        { self.hide_render => pub hide_render(&self, py: Python) -> Result<bool> }
        { self.hide_render = pub set_hide_render(&mut self, py: Python, value: bool) }
        { self.hide_select => pub hide_select(&self, py: Python) -> Result<bool> }
        { self.hide_select = pub set_hide_select(&mut self, py: Python, value: bool) }
        { self.hide_viewport => pub hide_viewport(&self, py: Python) -> Result<bool> }
        { self.hide_viewport = pub set_hide_viewport(&mut self, py: Python, value: bool) }
        { self.image_user => pub image_user(&self, py: Python) -> Result<&PyAny> }
        { self.instance_collection => pub instance_collection(&self, py: Python) -> Result<&PyAny> }
        { self.instance_faces_scale => pub instance_faces_scale(&self, py: Python) -> Result<f32> }
        { self.instance_type => pub instance_type(&self, py: Python) -> Result<String> }
        { self.is_from_instancer => pub is_from_instancer(&self, py: Python) -> Result<bool> }
        { self.is_from_set => pub is_from_set(&self, py: Python) -> Result<bool> }
        { self.is_holdout => pub is_holdout(&self, py: Python) -> Result<bool> }
        { self.is_instancer => pub is_instancer(&self, py: Python) -> Result<bool> }
        { self.is_shadow_catcher => pub is_shadow_catcher(&self, py: Python) -> Result<bool> }
        { self.lightgroup => pub lightgroup(&self, py: Python) -> Result<String> }
        { self.lineart => pub lineart(&self, py: Python) -> Result<&PyAny> }
        { self.location => pub location(&self, py: Python) -> Result<&PyAny> }
        { self.lock_location => pub lock_location(&self, py: Python) -> Result<&PyAny> }
        { self.lock_rotation => pub lock_rotation(&self, py: Python) -> Result<&PyAny> }
        { self.lock_rotation_w => pub lock_rotation_w(&self, py: Python) -> Result<&PyAny> }
        { self.lock_rotations_4d => pub lock_rotations_4d(&self, py: Python) -> Result<&PyAny> }
        { self.lock_scale => pub lock_scale(&self, py: Python) -> Result<&PyAny> }
        { self.material_slots => pub material_slots(&self, py: Python) -> Result<&PyAny> }
        { self.matrix_basis => pub matrix_basis(&self, py: Python) -> Result<&PyAny> }
        { self.matrix_local => pub matrix_local(&self, py: Python) -> Result<&PyAny> }
        { self.matrix_parent_inverse => pub matrix_parent_inverse(&self, py: Python) -> Result<&PyAny> }
        { self.matrix_world => pub matrix_world(&self, py: Python) -> Result<&PyAny> }
        { self.mode => pub mode(&self, py: Python) -> Result<ContextMode> }
        { self.modifiers => pub modifiers(&self, py: Python) -> Result<ObjectModifiers> }
        { self.motion_path => pub motion_path(&self, py: Python) -> Result<&PyAny> }
        { self.parent => pub parent(&self, py: Python) -> Result<Self> }
        { self.parent_bone => pub parent_bone(&self, py: Python) -> Result<String> }
        { self.parent_type => pub parent_type(&self, py: Python) -> Result<ObjectType> }
        { self.parent_vertices => pub parent_vertices(&self, py: Python) -> Result<&PyAny> }
        { self.particle_systems => pub particle_systems(&self, py: Python) -> Result<&PyAny> }
        { self.pass_index => pub pass_index(&self, py: Python) -> Result<i16> }
        { self.pose => pub pose(&self, py: Python) -> Result<&PyAny> }
        { self.rigid_body => pub rigid_body(&self, py: Python) -> Result<&PyAny> }
        { self.rigid_body_constraint => pub rigid_body_constraint(&self, py: Python) -> Result<&PyAny> }
        { self.rotation_axis_angle => pub rotation_axis_angle(&self, py: Python) -> Result<&PyAny> }
        { self.rotation_euler => pub rotation_euler(&self, py: Python) -> Result<&PyAny> }
        { self.rotation_mode => pub rotation_mode(&self, py: Python) -> Result<&PyAny> }
        { self.rotation_quaternion => pub rotation_quaternion(&self, py: Python) -> Result<&PyAny> }
        { self.scale => pub scale(&self, py: Python) -> Result<&PyAny> }
        { self.shader_effects => pub shader_effects(&self, py: Python) -> Result<&PyAny> }
        { self.show_all_edges => pub show_all_edges(&self, py: Python) -> Result<bool> }
        { self.show_all_edges = pub set_show_all_edges(&mut self, py: Python, value: bool) }
        { self.show_axis => pub show_axis(&self, py: Python) -> Result<bool> }
        { self.show_axis = pub set_show_axis(&mut self, py: Python, value: bool) }
        { self.show_bounds => pub show_bounds(&self, py: Python) -> Result<bool> }
        { self.show_bounds = pub set_show_bounds(&mut self, py: Python, value: bool) }
        { self.show_empty_image_only_axis_aligned => pub show_empty_image_only_axis_aligned(&self, py: Python) -> Result<bool> }
        { self.show_empty_image_only_axis_aligned = pub set_show_empty_image_only_axis_aligned(&mut self, py: Python, value: bool) }
        { self.show_empty_image_orthographic => pub show_empty_image_orthographic(&self, py: Python) -> Result<bool> }
        { self.show_empty_image_orthographic = pub set_show_empty_image_orthographic(&mut self, py: Python, value: bool) }
        { self.show_empty_image_perspective => pub show_empty_image_perspective(&self, py: Python) -> Result<bool> }
        { self.show_empty_image_perspective = pub set_show_empty_image_perspective(&mut self, py: Python, value: bool) }
        { self.show_in_front => pub show_in_front(&self, py: Python) -> Result<bool> }
        { self.show_in_front = pub set_show_in_front(&mut self, py: Python, value: bool) }
        { self.show_instancer_for_render => pub show_instancer_for_render(&self, py: Python) -> Result<bool> }
        { self.show_instancer_for_render = pub set_show_instancer_for_render(&mut self, py: Python, value: bool) }
        { self.show_instancer_for_viewport => pub show_instancer_for_viewport(&self, py: Python) -> Result<bool> }
        { self.show_instancer_for_viewport = pub set_show_instancer_for_viewport(&mut self, py: Python, value: bool) }
        { self.show_name => pub show_name(&self, py: Python) -> Result<bool> }
        { self.show_name = pub set_show_name(&mut self, py: Python, value: bool) }
        { self.show_only_shape_key => pub show_only_shape_key(&self, py: Python) -> Result<bool> }
        { self.show_only_shape_key = pub set_show_only_shape_key(&mut self, py: Python, value: bool) }
        { self.show_texture_space => pub show_texture_space(&self, py: Python) -> Result<bool> }
        { self.show_texture_space = pub set_show_texture_space(&mut self, py: Python, value: bool) }
        { self.show_transparent => pub show_transparent(&self, py: Python) -> Result<bool> }
        { self.show_transparent = pub set_show_transparent(&mut self, py: Python, value: bool) }
        { self.show_wire => pub show_wire(&self, py: Python) -> Result<bool> }
        { self.show_wire = pub set_show_wire(&mut self, py: Python, value: bool) }
        { self.soft_body => pub soft_body(&self, py: Python) -> Result<&PyAny> }
        { self.track_axis => pub track_axis(&self, py: Python) -> Result<&PyAny> }
        { self.up_axis => pub up_axis(&self, py: Python) -> Result<&PyAny> }
        { self.use_camera_lock_parent => pub use_camera_lock_parent(&self, py: Python) -> Result<bool> }
        { self.use_camera_lock_parent = pub set_use_camera_lock_parent(&mut self, py: Python, value: bool) }
        { self.use_dynamic_topology_sculpting => pub use_dynamic_topology_sculpting(&self, py: Python) -> Result<bool> }
        { self.use_empty_image_alpha => pub use_empty_image_alpha(&self, py: Python) -> Result<bool> }
        { self.use_empty_image_alpha = pub set_use_empty_image_alpha(&mut self, py: Python, value: bool) }
        { self.use_grease_pencil_lights => pub use_grease_pencil_lights(&self, py: Python) -> Result<bool> }
        { self.use_grease_pencil_lights = pub set_use_grease_pencil_lights(&mut self, py: Python, value: bool) }
        { self.use_instance_faces_scale => pub use_instance_faces_scale(&self, py: Python) -> Result<bool> }
        { self.use_instance_faces_scale = pub set_use_instance_faces_scale(&mut self, py: Python, value: bool) }
        { self.use_instance_vertices_rotation => pub use_instance_vertices_rotation(&self, py: Python) -> Result<bool> }
        { self.use_instance_vertices_rotation = pub set_use_instance_vertices_rotation(&mut self, py: Python, value: bool) }
        { self.use_mesh_mirror_x => pub use_mesh_mirror_x(&self, py: Python) -> Result<bool> }
        { self.use_mesh_mirror_x = pub set_use_mesh_mirror_x(&mut self, py: Python, value: bool) }
        { self.use_mesh_mirror_y => pub use_mesh_mirror_y(&self, py: Python) -> Result<bool> }
        { self.use_mesh_mirror_y = pub set_use_mesh_mirror_y(&mut self, py: Python, value: bool) }
        { self.use_mesh_mirror_z => pub use_mesh_mirror_z(&self, py: Python) -> Result<bool> }
        { self.use_mesh_mirror_z = pub set_use_mesh_mirror_z(&mut self, py: Python, value: bool) }
        { self.use_shape_key_edit_mode => pub use_shape_key_edit_mode(&self, py: Python) -> Result<bool> }
        { self.use_shape_key_edit_mode = pub set_use_shape_key_edit_mode(&mut self, py: Python, value: bool) }
        { self.use_simulation_cache => pub use_simulation_cache(&self, py: Python) -> Result<bool> }
        { self.use_simulation_cache = pub set_use_simulation_cache(&mut self, py: Python, value: bool) }
        { self.vertex_groups => pub vertex_groups(&self, py: Python) -> Result<&PyAny> }
        { self.visible_camera => pub visible_camera(&self, py: Python) -> Result<bool> }
        { self.visible_camera = pub set_visible_camera(&mut self, py: Python, value: bool) }
        { self.visible_diffuse => pub visible_diffuse(&self, py: Python) -> Result<bool> }
        { self.visible_diffuse = pub set_visible_diffuse(&mut self, py: Python, value: bool) }
        { self.visible_glossy => pub visible_glossy(&self, py: Python) -> Result<bool> }
        { self.visible_glossy = pub set_visible_glossy(&mut self, py: Python, value: bool) }
        { self.visible_shadow => pub visible_shadow(&self, py: Python) -> Result<bool> }
        { self.visible_shadow = pub set_visible_shadow(&mut self, py: Python, value: bool) }
        { self.visible_transmission => pub visible_transmission(&self, py: Python) -> Result<bool> }
        { self.visible_transmission = pub set_visible_transmission(&mut self, py: Python, value: bool) }
        { self.visible_volume_scatter => pub visible_volume_scatter(&self, py: Python) -> Result<bool> }
        { self.visible_volume_scatter = pub set_visible_volume_scatter(&mut self, py: Python, value: bool) }
        { self.children => pub children(&self, py: Python) -> Result<Vec<Self>> }
        { self.children_recursive => pub children_recursive(&self, py: Python) -> Result<Vec<Self>> }
        { self.users_collection => pub users_collection(&self, py: Python) -> Result<Vec<Collection>> }
        { self.users_scene => pub users_scene(&self, py: Python) -> Result<Vec<Scene>> }
        { self.select_get() => pub select_get(&self, py: Python, view_layer: Option<ViewLayer>) -> Result<bool> }
        { self.select_set() => pub select_set(&self, py: Python, state: bool, view_layer: Option<ViewLayer>) }
        { self.hide_get() => pub hide_get(&self, py: Python, view_layer: Option<ViewLayer>) -> Result<bool> }
        { self.hide_set() => pub hide_set(&self, py: Python, state: bool, view_layer: Option<ViewLayer>) }
        { self.visible_get() => pub visible_get(&self, py: Python, view_layer: Option<ViewLayer>, viewport: Option<SpaceView3D>) -> Result<bool> }
        { self.holdout_get() => pub holdout_get(&self, py: Python, view_layer: Option<ViewLayer>) -> Result<bool> }
        { self.indirect_only_get() => pub indirect_only_get(&self, py: Python, view_layer: Option<ViewLayer>) -> Result<bool> }
        { self.local_view_get() => pub local_view_get(&self, py: Python, viewport: SpaceView3D) -> Result<bool> }
        { self.local_view_set() => pub local_view_set(&self, py: Python, viewport: SpaceView3D, state: bool) }
        { self.visible_in_viewport_get() => pub visible_in_viewport_get(&self, py: Python, viewport: SpaceView3D) -> Result<bool> }
        // { self.convert_space() => pub convert_space(&self, py: Python, pose_bone=None, matrix=((0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0)), from_space='WORLD', to_space='WORLD') -> Result<&PyAny> }
        // { self.calc_matrix_camera() => pub calc_matrix_camera(&self, py: Python, x=1, y=1, scale_x=1.0, scale_y=1.0) -> Result<&PyAny> }
        // { self.camera_fit_coords() => pub camera_fit_coords(&self, py: Python, coordinates) -> Result<&PyAny> }
        // { self.crazyspace_eval() => pub crazyspace_eval(&self, py: Python, scene) -> Result<&PyAny> }
        // { self.crazyspace_displacement_to_deformed() => pub crazyspace_displacement_to_deformed(&self, py: Python, vertex_index=0, displacement=(0.0, 0.0, 0.0)) -> Result<&PyAny> }
        // { self.crazyspace_displacement_to_original() => pub crazyspace_displacement_to_original(&self, py: Python, vertex_index=0, displacement=(0.0, 0.0, 0.0)) -> Result<&PyAny> }
        // { self.crazyspace_eval_clear() => pub crazyspace_eval_clear(&self, py: Python) -> Result<&PyAny> }
        { self.to_mesh() => pub to_mesh(&self, py: Python) -> Result<Mesh> }
        { self.to_mesh_clear() => pub to_mesh_clear(&self, py: Python) }
        { self.to_curve() => pub to_curve(&self, py: Python, apply_modifiers: bool) -> Result<Curve> }
        { self.to_curve_clear() => pub to_curve_clear(&self, py: Python) }
        { self.find_armature() => pub find_armature(&self, py: Python) -> Result<Self> }
        // { self.shape_key_add() => pub shape_key_add(&self, py: Python, name='Key', from_mix: bool) -> Result<&PyAny> }
        // { self.shape_key_remove() => pub shape_key_remove(&self, py: Python, key) }
        // { self.shape_key_clear() => pub shape_key_clear(&self, py: Python) }
        { self.ray_cast() => pub ray_cast(&self, py: Python, origin: [f32; 3], direction: [f32; 3], distance: f32) -> Result<(bool, [f32; 3], [f32; 3], i32)> }
        { self.closest_point_on_mesh() => pub closest_point_on_mesh(&self, py: Python, origin: [f32; 3], distance: f32) -> Result<(bool, [f32; 3], [f32; 3], i32)> }
        { self.is_modified() => pub is_modified(&self, py: Python, scene: Scene, settings: RenderVariant) -> Result<bool> }
        { self.is_deform_modified() => pub is_deform_modified(&self, py: Python, scene: Scene, settings: RenderVariant) -> Result<bool> }
        { self.update_from_editmode() => pub update_from_editmode(&self, py: Python) -> Result<bool> }
        { self.cache_release() => pub cache_release(&self, py: Python) }
        { self.generate_gpencil_strokes() => pub generate_gpencil_strokes(&self, py: Python, grease_pencil_object: &Self, use_collections: bool, scale_thickness: f32, sample: f32) -> Result<bool> }
    }
}

impl From<PyObject> for Object {
    fn from(value: PyObject) -> Self {
        Self(value)
    }
}

impl From<&PyAny> for Object {
    fn from(value: &PyAny) -> Self {
        Self(value.into())
    }
}

impl pyo3::FromPyObject<'_> for Object {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(Self(value.into()))
    }
}

impl pyo3::ToPyObject for Object {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.as_ref(py).to_object(py)
    }
}

impl Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Python::with_gil(|py| write!(f, "Object({})", self.as_ref(py)))
    }
}
