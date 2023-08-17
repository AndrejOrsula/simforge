//! <https://docs.blender.org/api/latest/bpy.context.html>
use super::*;

#[repr(transparent)]
#[derive(derive_more::Deref)]
pub struct TempOverride<'py>(&'py PyAny);

impl<'py> TempOverride<'py> {
    pub fn new(py: Python<'py>, overrides: &'py PyDict) -> Result<Self> {
        let temp_override: Self = with_gil::fn_temp_override(py)?
            .call((), Some(overrides))?
            .into();
        temp_override.enter(py)?;
        Ok(temp_override)
    }

    fn enter(&'py self, py: Python<'py>) -> Result<()> {
        self.call_method0(intern!(py, "__enter__"))?;
        Ok(())
    }

    fn exit(&'py self, py: Python<'py>) -> Result<()> {
        self.call_method0(intern!(py, "__exit__"))?;
        Ok(())
    }
}

impl<'py> Drop for TempOverride<'py> {
    fn drop(&mut self) {
        Python::with_gil(|py| self.exit(py)).unwrap();
    }
}

impl<'py> From<&'py PyAny> for TempOverride<'py> {
    fn from(value: &'py PyAny) -> Self {
        Self(value)
    }
}

bind_python! {
    { with_gil::fn_temp_override as pub fn_temp_override() -> Result<PyObject> }

    // Global context <https://docs.blender.org/api/latest/bpy.context.html#global-context>
    { with_gil::area as pub area() -> Result<PyObject> }
    { with_gil::asset_file_handle as pub asset_file_handle() -> Result<PyObject> }
    { with_gil::blend_data as pub blend_data() -> Result<PyObject> }
    { with_gil::collection as pub collection() -> Result<Collection> }
    { with_gil::engine as pub engine() -> Result<PyObject> }
    { with_gil::gizmo_group as pub gizmo_group() -> Result<PyObject> }
    { with_gil::layer_collection as pub layer_collection() -> Result<PyObject> }
    { with_gil::mode as pub mode() -> Result<ContextMode> }
    { with_gil::preferences as pub preferences() -> Result<PyObject> }
    { with_gil::region as pub region() -> Result<PyObject> }
    { with_gil::region_data as pub region_data() -> Result<PyObject> }
    { with_gil::scene as pub scene() -> Result<PyObject> }
    { with_gil::screen as pub screen() -> Result<PyObject> }
    { with_gil::space_data as pub space_data() -> Result<PyObject> }
    { with_gil::tool_settings as pub tool_settings() -> Result<PyObject> }
    { with_gil::view_layer as pub view_layer() -> Result<ViewLayer> }
    { with_gil::window as pub window() -> Result<PyObject> }
    { with_gil::window_manager as pub window_manager() -> Result<PyObject> }
    { with_gil::workspace as pub workspace() -> Result<PyObject> }

    // Buttons context <https://docs.blender.org/api/latest/bpy.context.html#buttons-context>
    { with_gil::texture_slot as pub texture_slot() -> Result<PyObject> }
    { with_gil::mesh as pub mesh() -> Result<PyObject> }
    { with_gil::armature as pub armature() -> Result<PyObject> }
    { with_gil::lattice as pub lattice() -> Result<PyObject> }
    { with_gil::curve as pub curve() -> Result<PyObject> }
    { with_gil::meta_ball as pub meta_ball() -> Result<PyObject> }
    { with_gil::speaker as pub speaker() -> Result<PyObject> }
    { with_gil::lightprobe as pub lightprobe() -> Result<PyObject> }
    { with_gil::camera as pub camera() -> Result<PyObject> }
    { with_gil::material_slot as pub material_slot() -> Result<PyObject> }
    { with_gil::texture as pub texture() -> Result<PyObject> }
    { with_gil::texture_user as pub texture_user() -> Result<PyObject> }
    { with_gil::texture_user_property as pub texture_user_property() -> Result<PyObject> }
    { with_gil::bone as pub bone() -> Result<PyObject> }
    { with_gil::edit_bone as pub edit_bone() -> Result<PyObject> }
    { with_gil::pose_bone as pub pose_bone() -> Result<PyObject> }
    { with_gil::particle_system as pub particle_system() -> Result<PyObject> }
    { with_gil::particle_system_editable as pub particle_system_editable() -> Result<PyObject> }
    { with_gil::particle_settings as pub particle_settings() -> Result<PyObject> }
    { with_gil::cloth as pub cloth() -> Result<PyObject> }
    { with_gil::soft_body as pub soft_body() -> Result<PyObject> }
    { with_gil::fluid as pub fluid() -> Result<PyObject> }
    { with_gil::collision as pub collision() -> Result<PyObject> }
    { with_gil::brush as pub brush() -> Result<PyObject> }
    { with_gil::dynamic_paint as pub dynamic_paint() -> Result<PyObject> }
    { with_gil::line_style as pub line_style() -> Result<PyObject> }
    { with_gil::gpencil as pub gpencil() -> Result<PyObject> }
    { with_gil::curves as pub curves() -> Result<PyObject> }
    { with_gil::volume as pub volume() -> Result<PyObject> }

    // Clip context <https://docs.blender.org/api/latest/bpy.context.html#clip-context>
    { with_gil::edit_movieclip as pub edit_movieclip() -> Result<PyObject> }

    // File context <https://docs.blender.org/api/latest/bpy.context.html#file-context>
    { with_gil::active_file as pub active_file() -> Result<PyObject> }
    { with_gil::selected_files as pub selected_files() -> Result<Vec<PyObject>> }
    { with_gil::asset_library_ref as pub asset_library_ref() -> Result<PyObject> }
    { with_gil::selected_asset_files as pub selected_asset_files() -> Result<Vec<PyObject>> }
    { with_gil::id as pub id() -> Result<PyObject> }
    { with_gil::selected_ids as pub selected_ids() -> Result<Vec<PyObject>> }

    // Image context <https://docs.blender.org/api/latest/bpy.context.html#image-context>
    { with_gil::edit_image as pub edit_image() -> Result<PyObject> }
    { with_gil::edit_mask as pub edit_mask() -> Result<PyObject> }

    // Node context <https://docs.blender.org/api/latest/bpy.context.html#node-context>
    { with_gil::selected_nodes as pub selected_nodes() -> Result<Vec<PyObject>> }
    { with_gil::active_node as pub active_node() -> Result<PyObject> }
    { with_gil::light as pub light() -> Result<PyObject> }
    { with_gil::material as pub material() -> Result<PyObject> }
    { with_gil::world as pub world() -> Result<PyObject> }

    // Screen context <https://docs.blender.org/api/latest/bpy.context.html#screen-context>
    { with_gil::visible_objects as pub visible_objects() -> Result<Vec<Object>> }
    { with_gil::selectable_objects as pub selectable_objects() -> Result<Vec<Object>> }
    { with_gil::selected_objects as pub selected_objects() -> Result<Vec<Object>> }
    { with_gil::editable_objects as pub editable_objects() -> Result<Vec<Object>> }
    { with_gil::selected_editable_objects as pub selected_editable_objects() -> Result<Vec<Object>> }
    { with_gil::objects_in_mode as pub objects_in_mode() -> Result<Vec<Object>> }
    { with_gil::objects_in_mode_unique_data as pub objects_in_mode_unique_data() -> Result<Vec<Object>> }
    { with_gil::visible_bones as pub visible_bones() -> Result<Vec<PyObject>> }
    { with_gil::editable_bones as pub editable_bones() -> Result<Vec<PyObject>> }
    { with_gil::selected_bones as pub selected_bones() -> Result<Vec<PyObject>> }
    { with_gil::selected_editable_bones as pub selected_editable_bones() -> Result<Vec<PyObject>> }
    { with_gil::visible_pose_bones as pub visible_pose_bones() -> Result<Vec<PyObject>> }
    { with_gil::selected_pose_bones as pub selected_pose_bones() -> Result<Vec<PyObject>> }
    { with_gil::selected_pose_bones_from_active_object as pub selected_pose_bones_from_active_object() -> Result<Vec<PyObject>> }
    { with_gil::active_bone as pub active_bone() -> Result<PyObject> }
    { with_gil::active_pose_bone as pub active_pose_bone() -> Result<PyObject> }
    { with_gil::active_object as pub active_object() -> Result<Object> }
    { with_gil::object as pub object() -> Result<Object> }
    { with_gil::edit_object as pub edit_object() -> Result<Object> }
    { with_gil::sculpt_object as pub sculpt_object() -> Result<Object> }
    { with_gil::vertex_paint_object as pub vertex_paint_object() -> Result<Object> }
    { with_gil::weight_paint_object as pub weight_paint_object() -> Result<Object> }
    { with_gil::image_paint_object as pub image_paint_object() -> Result<Object> }
    { with_gil::particle_edit_object as pub particle_edit_object() -> Result<Object> }
    { with_gil::pose_object as pub pose_object() -> Result<Object> }
    { with_gil::active_sequence_strip as pub active_sequence_strip() -> Result<PyObject> }
    { with_gil::sequences as pub sequences() -> Result<Vec<PyObject>> }
    { with_gil::selected_sequences as pub selected_sequences() -> Result<Vec<PyObject>> }
    { with_gil::selected_editable_sequences as pub selected_editable_sequences() -> Result<Vec<PyObject>> }
    { with_gil::active_nla_track as pub active_nla_track() -> Result<PyObject> }
    { with_gil::active_nla_strip as pub active_nla_strip() -> Result<PyObject> }
    { with_gil::selected_nla_strips as pub selected_nla_strips() -> Result<Vec<PyObject>> }
    { with_gil::selected_movieclip_tracks as pub selected_movieclip_tracks() -> Result<Vec<PyObject>> }
    { with_gil::gpencil_data as pub gpencil_data() -> Result<PyObject> }
    { with_gil::gpencil_data_owner as pub gpencil_data_owner() -> Result<PyObject> }
    { with_gil::annotation_data as pub annotation_data() -> Result<PyObject> }
    { with_gil::annotation_data_owner as pub annotation_data_owner() -> Result<PyObject> }
    { with_gil::visible_gpencil_layers as pub visible_gpencil_layers() -> Result<Vec<PyObject>> }
    { with_gil::editable_gpencil_layers as pub editable_gpencil_layers() -> Result<Vec<PyObject>> }
    { with_gil::editable_gpencil_strokes as pub editable_gpencil_strokes() -> Result<Vec<PyObject>> }
    { with_gil::active_gpencil_layer as pub active_gpencil_layer() -> Result<Vec<PyObject>> }
    { with_gil::active_gpencil_frame as pub active_gpencil_frame() -> Result<Vec<PyObject>> }
    { with_gil::active_annotation_layer as pub active_annotation_layer() -> Result<PyObject> }
    { with_gil::active_operator as pub active_operator() -> Result<PyObject> }
    { with_gil::active_action as pub active_action() -> Result<PyObject> }
    { with_gil::selected_visible_actions as pub selected_visible_actions() -> Result<Vec<PyObject>> }
    { with_gil::selected_editable_actions as pub selected_editable_actions() -> Result<Vec<PyObject>> }
    { with_gil::visible_fcurves as pub visible_fcurves() -> Result<Vec<PyObject>> }
    { with_gil::editable_fcurves as pub editable_fcurves() -> Result<Vec<PyObject>> }
    { with_gil::selected_visible_fcurves as pub selected_visible_fcurves() -> Result<Vec<PyObject>> }
    { with_gil::selected_editable_fcurves as pub selected_editable_fcurves() -> Result<Vec<PyObject>> }
    { with_gil::active_editable_fcurve as pub active_editable_fcurve() -> Result<PyObject> }
    { with_gil::selected_editable_keyframes as pub selected_editable_keyframes() -> Result<Vec<PyObject>> }
    { with_gil::ui_list as pub ui_list() -> Result<PyObject> }

    // Text context <https://docs.blender.org/api/latest/bpy.context.html#text-context>
    { with_gil::edit_text as pub edit_text() -> Result<PyObject> }
}

pub mod with_gil {
    use super::*;

    bind_python! { bpy.context.temp_override => pub fn fn_temp_override(py: Python) -> Result<&PyAny> }

    // Global context <https://docs.blender.org/api/latest/bpy.context.html#global-context>
    bind_python! { bpy.context.area => pub fn area(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.asset_file_handle => pub fn asset_file_handle(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.blend_data => pub fn blend_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.collection => pub fn collection(py: Python) -> Result<Collection> }
    bind_python! { bpy.context.engine => pub fn engine(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.gizmo_group => pub fn gizmo_group(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.layer_collection => pub fn layer_collection(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.mode => pub fn mode(py: Python) -> Result<ContextMode> }
    bind_python! { bpy.context.preferences => pub fn preferences(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.region => pub fn region(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.region_data => pub fn region_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.scene => pub fn scene(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.screen => pub fn screen(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.space_data => pub fn space_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.tool_settings => pub fn tool_settings(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.view_layer => pub fn view_layer(py: Python) -> Result<ViewLayer> }
    bind_python! { bpy.context.window => pub fn window(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.window_manager => pub fn window_manager(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.workspace => pub fn workspace(py: Python) -> Result<&PyAny> }

    // Buttons context <https://docs.blender.org/api/latest/bpy.context.html#buttons-context>
    bind_python! { bpy.context.texture_slot => pub fn texture_slot(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.mesh => pub fn mesh(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.armature => pub fn armature(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.lattice => pub fn lattice(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.curve => pub fn curve(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.meta_ball => pub fn meta_ball(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.speaker => pub fn speaker(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.lightprobe => pub fn lightprobe(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.camera => pub fn camera(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.material_slot => pub fn material_slot(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.texture => pub fn texture(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.texture_user => pub fn texture_user(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.texture_user_property => pub fn texture_user_property(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.bone => pub fn bone(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.edit_bone => pub fn edit_bone(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.pose_bone => pub fn pose_bone(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.particle_system => pub fn particle_system(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.particle_system_editable => pub fn particle_system_editable(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.particle_settings => pub fn particle_settings(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.cloth => pub fn cloth(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.soft_body => pub fn soft_body(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.fluid => pub fn fluid(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.collision => pub fn collision(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.brush => pub fn brush(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.dynamic_paint => pub fn dynamic_paint(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.line_style => pub fn line_style(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.gpencil => pub fn gpencil(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.curves => pub fn curves(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.volume => pub fn volume(py: Python) -> Result<&PyAny> }

    // Clip context <https://docs.blender.org/api/latest/bpy.context.html#clip-context>
    bind_python! { bpy.context.edit_movieclip => pub fn edit_movieclip(py: Python) -> Result<&PyAny> }

    // File context <https://docs.blender.org/api/latest/bpy.context.html#file-context>
    bind_python! { bpy.context.active_file => pub fn active_file(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_files => pub fn selected_files(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.asset_library_ref => pub fn asset_library_ref(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_asset_files => pub fn selected_asset_files(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.id => pub fn id(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_ids => pub fn selected_ids(py: Python) -> Result<Vec<&PyAny>> }

    // Image context <https://docs.blender.org/api/latest/bpy.context.html#image-context>
    bind_python! { bpy.context.edit_image => pub fn edit_image(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.edit_mask => pub fn edit_mask(py: Python) -> Result<&PyAny> }

    // Node context <https://docs.blender.org/api/latest/bpy.context.html#node-context>
    bind_python! { bpy.context.selected_nodes => pub fn selected_nodes(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_node => pub fn active_node(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.light => pub fn light(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.material => pub fn material(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.world => pub fn world(py: Python) -> Result<&PyAny> }

    // Screen context <https://docs.blender.org/api/latest/bpy.context.html#screen-context>
    bind_python! { bpy.context.visible_objects => pub fn visible_objects(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.selectable_objects => pub fn selectable_objects(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.selected_objects => pub fn selected_objects(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.editable_objects => pub fn editable_objects(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.selected_editable_objects => pub fn selected_editable_objects(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.objects_in_mode => pub fn objects_in_mode(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.objects_in_mode_unique_data => pub fn objects_in_mode_unique_data(py: Python) -> Result<Vec<Object>> }
    bind_python! { bpy.context.visible_bones => pub fn visible_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.editable_bones => pub fn editable_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_bones => pub fn selected_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_editable_bones => pub fn selected_editable_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.visible_pose_bones => pub fn visible_pose_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_pose_bones => pub fn selected_pose_bones(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_pose_bones_from_active_object => pub fn selected_pose_bones_from_active_object(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_bone => pub fn active_bone(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.active_pose_bone => pub fn active_pose_bone(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.active_object => pub fn active_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.object => pub fn object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.edit_object => pub fn edit_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.sculpt_object => pub fn sculpt_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.vertex_paint_object => pub fn vertex_paint_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.weight_paint_object => pub fn weight_paint_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.image_paint_object => pub fn image_paint_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.particle_edit_object => pub fn particle_edit_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.pose_object => pub fn pose_object(py: Python) -> Result<Object> }
    bind_python! { bpy.context.active_sequence_strip => pub fn active_sequence_strip(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.sequences => pub fn sequences(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_sequences => pub fn selected_sequences(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_editable_sequences => pub fn selected_editable_sequences(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_nla_track => pub fn active_nla_track(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.active_nla_strip => pub fn active_nla_strip(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_nla_strips => pub fn selected_nla_strips(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_movieclip_tracks => pub fn selected_movieclip_tracks(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.gpencil_data => pub fn gpencil_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.gpencil_data_owner => pub fn gpencil_data_owner(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.annotation_data => pub fn annotation_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.annotation_data_owner => pub fn annotation_data_owner(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.visible_gpencil_layers => pub fn visible_gpencil_layers(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.editable_gpencil_layers => pub fn editable_gpencil_layers(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.editable_gpencil_strokes => pub fn editable_gpencil_strokes(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_gpencil_layer => pub fn active_gpencil_layer(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_gpencil_frame => pub fn active_gpencil_frame(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_annotation_layer => pub fn active_annotation_layer(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.active_operator => pub fn active_operator(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.active_action => pub fn active_action(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_visible_actions => pub fn selected_visible_actions(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_editable_actions => pub fn selected_editable_actions(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.visible_fcurves => pub fn visible_fcurves(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.editable_fcurves => pub fn editable_fcurves(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_visible_fcurves => pub fn selected_visible_fcurves(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.selected_editable_fcurves => pub fn selected_editable_fcurves(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.active_editable_fcurve => pub fn active_editable_fcurve(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.context.selected_editable_keyframes => pub fn selected_editable_keyframes(py: Python) -> Result<Vec<&PyAny>> }
    bind_python! { bpy.context.ui_list => pub fn ui_list(py: Python) -> Result<&PyAny> }

    // Text context <https://docs.blender.org/api/latest/bpy.context.html#text-context>
    bind_python! { bpy.context.edit_text => pub fn edit_text(py: Python) -> Result<&PyAny> }
}
