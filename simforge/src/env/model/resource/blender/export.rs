use crate::utils::{Result, SimforgeError};
use bevy_reflect::prelude::*;
use bevy_reflect::Reflect;
use figment::{
    providers::{Env, Format},
    Figment,
};
use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyDict};
use serde::Deserialize;
use std::convert::{From, TryFrom};
use std::fmt::Debug;

use simforge_derive::TryIntoPyDict;

pub enum ExportFormat {
    /// Alembic
    ABC,
    /// Collada
    DAE,
    FBX,
    GLTF,
    OBJ,
    PLY,
    STL,
    USD,
    X3D,
}

pub struct ExportCfgBuilder {
    cfg: ExportCfg,
}

impl ExportCfgBuilder {
    pub fn filepath(mut self, filepath: String) -> Self {
        self.cfg.filepath = filepath;
        self
    }

    pub fn build(self) -> ExportCfg {
        self.cfg
    }
}

#[derive(Reflect, Clone, Deserialize, Debug, TryIntoPyDict)]
pub struct ExportCfg {
    pub filepath: String,
    pub check_existing: bool,
}

impl Default for ExportCfg {
    fn default() -> Self {
        Self {
            filepath: String::new(),
            check_existing: true,
        }
    }
}

pub mod export_mesh {
    use super::*;

    /// https://docs.blender.org/api/latest/bpy.ops.export_mesh.html#bpy.ops.export_mesh.ply
    /// bpy.ops.export_mesh.ply(filepath="", check_existing=True, use_ascii=False, use_selection=False, use_mesh_modifiers=True, use_normals=True, use_uv_coords=True, use_colors=True, global_scale=1.0, axis_forward="Y", axis_up="Z")
    pub fn ply(cfg: ExportCfg) -> Result<()> {
        let kwargs: Py<PyDict> = cfg.try_into()?;

        Python::with_gil(|py| {
            let bpy = PyModule::import(py, "bpy")?;

            bpy.getattr("ops")
                .unwrap()
                .getattr("export_mesh")
                .unwrap()
                .call_method("ply", (), Some(kwargs.as_ref(py)))?;

            Ok(())
        })
    }

    /// https://docs.blender.org/api/latest/bpy.ops.export_mesh.html#bpy.ops.export_mesh.stl
    /// bpy.ops.export_mesh.stl(filepath="", check_existing=True, use_selection=False, global_scale=1.0, use_scene_unit=False, ascii=False, use_mesh_modifiers=True, batch_mode="OFF", global_space=((0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0)), axis_forward="Y", axis_up="Z")
    pub fn stl() -> Result<()> {
        unimplemented!()
    }
}

pub mod export_scene {
    use super::*;

    /// https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.alembic_export
    /// bpy.ops.wm.alembic_export(filepath="", check_existing=True, start=-2147483648, end=-2147483648, xsamples=1, gsamples=1, sh_open=0.0, sh_close=1.0, selected=False, visible_objects_only=False, flatten=False, uvs=True, packuv=True, normals=True, vcolors=False, orcos=True, face_sets=False, subdiv_schema=False, apply_subdiv=False, curves_as_mesh=False, use_instancing=True, global_scale=1.0, triangulate=False, quad_method="SHORTEST_DIAGONAL", ngon_method="BEAUTY", export_hair=True, export_particles=True, export_custom_properties=True, as_background_job=False, evaluation_mode="RENDER", init_scene_frame_range=True)
    pub fn abc() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.collada_export
    /// bpy.ops.wm.collada_export(filepath="", check_existing=True, prop_bc_export_ui_section="main", apply_modifiers=False, export_mesh_type=0, export_mesh_type_selection="view", export_global_forward_selection="Y", export_global_up_selection="Z", apply_global_orientation=False, selected=False, include_children=False, include_armatures=False, include_shapekeys=False, deform_bones_only=False, include_animations=True, include_all_actions=True, export_animation_type_selection="sample", sampling_rate=1, keep_smooth_curves=False, keep_keyframes=False, keep_flat_curves=False, active_uv_only=False, use_texture_copies=True, triangulate=True, use_object_instantiation=True, use_blender_profile=True, sort_by_name=False, export_object_transformation_type=0, export_object_transformation_type_selection="matrix", export_animation_transformation_type=0, export_animation_transformation_type_selection="matrix", open_sim=False, limit_precision=False, keep_bind_info=False)
    pub fn dae() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.fbx
    /// bpy.ops.export_scene.fbx(filepath="", check_existing=True, use_selection=False, use_visible=False, use_active_collection=False, global_scale=1.0, apply_unit_scale=True, apply_scale_options="FBX_SCALE_NONE", use_space_transform=True, bake_space_transform=False, object_types={"ARMATURE", "CAMERA", "EMPTY", "LIGHT", "MESH", "OTHER"}, use_mesh_modifiers=True, use_mesh_modifiers_render=True, mesh_smooth_type="OFF", colors_type="SRGB", prioritize_active_color=False, use_subsurf=False, use_mesh_edges=False, use_tspace=False, use_triangles=False, use_custom_props=False, add_leaf_bones=True, primary_bone_axis="Y", secondary_bone_axis="X", use_armature_deform_only=False, armature_nodetype="NULL", bake_anim=True, bake_anim_use_all_bones=True, bake_anim_use_nla_strips=True, bake_anim_use_all_actions=True, bake_anim_force_startend_keying=True, bake_anim_step=1.0, bake_anim_simplify_factor=1.0, path_mode="AUTO", embed_textures=False, batch_mode="OFF", use_batch_own_dir=True, use_metadata=True, axis_forward="-Z", axis_up="Y")
    pub fn fbx() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.gltf
    /// bpy.ops.export_scene.gltf(filepath="", check_existing=True, export_import_convert_lighting_mode="SPEC", gltf_export_id="", export_format="GLB", ui_tab="GENERAL", export_copyright="", export_image_format="AUTO", export_texture_dir="", export_jpeg_quality=75, export_keep_originals=False, export_texcoords=True, export_normals=True, export_draco_mesh_compression_enable=False, export_draco_mesh_compression_level=6, export_draco_position_quantization=14, export_draco_normal_quantization=10, export_draco_texcoord_quantization=12, export_draco_color_quantization=10, export_draco_generic_quantization=12, export_tangents=False, export_materials="EXPORT", export_original_specular=False, export_colors=True, export_attributes=False, use_mesh_edges=False, use_mesh_vertices=False, export_cameras=False, use_selection=False, use_visible=False, use_renderable=False, use_active_collection_with_nested=True, use_active_collection=False, use_active_scene=False, export_extras=False, export_yup=True, export_apply=False, export_animations=True, export_frame_range=False, export_frame_step=1, export_force_sampling=True, export_animation_mode="ACTIONS", export_nla_strips_merged_animation_name="Animation", export_def_bones=False, export_hierarchy_flatten_bones=False, export_optimize_animation_size=True, export_optimize_animation_keep_anim_armature=True, export_optimize_animation_keep_anim_object=False, export_negative_frame="SLIDE", export_anim_slide_to_zero=False, export_bake_animation=False, export_anim_single_armature=True, export_reset_pose_bones=True, export_current_frame=False, export_rest_position_armature=True, export_anim_scene_split_object=True, export_skins=True, export_all_influences=False, export_morph=True, export_morph_normal=True, export_morph_tangent=False, export_morph_animation=True, export_morph_reset_sk_data=True, export_lights=False, export_nla_strips=True, will_save_settings=False)
    pub fn gltf() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.obj
    /// bpy.ops.export_scene.obj(filepath="", check_existing=True, use_selection=False, use_animation=False, use_mesh_modifiers=True, use_edges=True, use_smooth_groups=False, use_smooth_groups_bitflags=False, use_normals=True, use_uvs=True, use_materials=True, use_triangles=False, use_nurbs=False, use_vertex_groups=False, use_blen_objects=True, group_by_object=False, group_by_material=False, keep_vertex_order=False, global_scale=1.0, path_mode="AUTO", axis_forward="-Z", axis_up="Y")
    ///
    /// https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.obj_export
    /// bpy.ops.wm.obj_export(filepath="", check_existing=True, export_animation=False, start_frame=-2147483648, end_frame=2147483647, forward_axis="NEGATIVE_Z", up_axis="Y", global_scale=1.0, apply_modifiers=True, export_eval_mode="DAG_EVAL_VIEWPORT", export_selected_objects=False, export_uv=True, export_normals=True, export_colors=False, export_materials=True, export_pbr_extensions=False, path_mode="AUTO", export_triangulated_mesh=False, export_curves_as_nurbs=False, export_object_groups=False, export_material_groups=False, export_vertex_groups=False, export_smooth_groups=False, smooth_group_bitflags=False)
    pub fn obj() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.x3d
    /// bpy.ops.export_scene.x3d(filepath="", check_existing=True, use_selection=False, use_mesh_modifiers=True, use_triangulate=False, use_normals=False, use_compress=False, use_hierarchy=True, name_decorations=True, use_h3d=False, global_scale=1.0, path_mode="AUTO", axis_forward="Z", axis_up="Y")
    pub fn x3d() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.ply_export
    /// bpy.ops.wm.ply_export(filepath="", check_existing=True, forward_axis="Y", up_axis="Z", global_scale=1.0, apply_modifiers=True, export_selected_objects=False, export_uv=True, export_normals=False, export_colors="SRGB", export_triangulated_mesh=False, ascii_format=False)
    pub fn ply() -> Result<()> {
        unimplemented!()
    }

    /// https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.usd_export
    /// bpy.ops.wm.usd_export(filepath="", check_existing=True, selected_objects_only=False, visible_objects_only=True, export_animation=False, export_hair=False, export_uvmaps=True, export_normals=True, export_materials=True, use_instancing=False, evaluation_mode="RENDER", generate_preview_surface=True, export_textures=True, overwrite_textures=False, relative_paths=True, root_prim_path="")
    pub fn usd() -> Result<()> {
        unimplemented!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export() {
        let mut cfg = ExportCfg::default();
        cfg.filepath = "target/test.ply".to_string();

        Python::with_gil(|py| {
            let bpy = PyModule::import(py, "bpy").unwrap();

            let kwargs = PyDict::new(py);
            kwargs.set_item("size", 10.0)?;
            kwargs.set_item("location", (0.0, 0.0, 0.0))?;
            bpy.getattr("ops")
                .unwrap()
                .getattr("mesh")
                .unwrap()
                .call_method("primitive_cube_add", (), Some(kwargs))
                .unwrap();

            let kwargs = PyDict::new(py);
            kwargs.set_item("size", 5.0)?;
            kwargs.set_item("location", (0.0, 0.0, 10.0))?;
            bpy.getattr("ops")
                .unwrap()
                .getattr("mesh")
                .unwrap()
                .call_method("primitive_cube_add", (), Some(kwargs))
                .unwrap();

            Ok::<(), PyErr>(())
        })
        .unwrap();

        export_mesh::ply(cfg.clone()).unwrap();

        // Remove the file
        std::fs::remove_file(cfg.filepath).unwrap();
    }
}
