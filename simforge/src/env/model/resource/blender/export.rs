use crate::utils::{Result, SimforgeError};
use derive_builder::Builder;
use pyo3::{
    intern,
    types::{PyAny, PyDict, PyModule},
    Py, Python,
};
use simforge_derive::StructIntoPyDict;
use std::{
    borrow::Cow,
    convert::From,
    fmt::Debug,
    path::{Path, PathBuf},
};

pub trait BlenderExport: Default + Into<Py<PyDict>> + Into<Self::BuilderType> {
    type BuilderType: Default;
    const FN_MODULE_PATH: &'static [&'static str];

    fn export<T: AsRef<Path>>(self, filepath: &T) -> Result<PathBuf> {
        let filepath = filepath.as_ref();

        if filepath.as_os_str().is_empty() {
            return Err(SimforgeError::ValueError(
                "Filepath cannot be empty".to_string(),
            ));
        }

        if filepath.is_dir() {
            return Err(SimforgeError::ValueError(
                "Filepath cannot be a directory".to_string(),
            ));
        }

        let filepath = if let Some(extension) = filepath.extension() {
            if extension.is_empty() || extension.to_ascii_lowercase() == self.extension() {
                Cow::Borrowed(filepath)
            } else {
                return Err(SimforgeError::ValueError(format!(
                    "Invalid file extension (expected: '{}', actual: '{}')",
                    self.extension(),
                    extension.to_str().unwrap()
                )));
            }
        } else {
            Cow::Owned(filepath.with_extension(self.extension()))
        };

        let kwargs: Py<PyDict> = self.into();
        Python::with_gil(|py| -> Result<()> {
            let bpy: &PyAny = PyModule::import(py, intern!(py, "bpy"))?;
            let export_fn = Self::FN_MODULE_PATH
                .iter()
                .fold(bpy, |attr, attr_name| attr.getattr(*attr_name).unwrap());

            let kwargs = kwargs.as_ref(py);
            kwargs.set_item(intern!(py, "filepath"), &filepath)?;

            export_fn.call((), Some(kwargs))?;
            Ok(())
        })?;

        Ok(filepath.into_owned())
    }

    fn builder() -> Self::BuilderType {
        Self::BuilderType::default()
    }

    fn configure(self) -> Self::BuilderType {
        self.into()
    }

    fn extension(&self) -> &str;
}

pub enum BlenderExporter {
    Abc(AbcExporter),
    Dae(DaeExporter),
    Fbx(FbxExporter),
    Gltf(GltfExporter),
    Obj(ObjExporter),
    Ply(PlyExporter),
    Stl(StlExporter),
    Usd(UsdExporter),
    X3d(X3dExporter),
}

impl BlenderExporter {
    pub fn new<T: Default + Into<BlenderExporter>>() -> Self {
        T::default().into()
    }

    pub fn export<T: AsRef<Path>>(self, filepath: &T) -> Result<PathBuf> {
        match self {
            Self::Abc(exporter) => exporter.export(filepath),
            Self::Dae(exporter) => exporter.export(filepath),
            Self::Fbx(exporter) => exporter.export(filepath),
            Self::Gltf(exporter) => exporter.export(filepath),
            Self::Obj(exporter) => exporter.export(filepath),
            Self::Ply(exporter) => exporter.export(filepath),
            Self::Stl(exporter) => exporter.export(filepath),
            Self::Usd(exporter) => exporter.export(filepath),
            Self::X3d(exporter) => exporter.export(filepath),
        }
    }

    pub fn export_with<E: Default + Into<BlenderExporter>, T: AsRef<Path>>(
        filepath: &T,
    ) -> Result<PathBuf> {
        Self::new::<E>().export(filepath)
    }

    pub fn extension(&self) -> &str {
        match self {
            Self::Abc(exporter) => exporter.extension(),
            Self::Dae(exporter) => exporter.extension(),
            Self::Fbx(exporter) => exporter.extension(),
            Self::Gltf(exporter) => exporter.extension(),
            Self::Obj(exporter) => exporter.extension(),
            Self::Ply(exporter) => exporter.extension(),
            Self::Stl(exporter) => exporter.extension(),
            Self::Usd(exporter) => exporter.extension(),
            Self::X3d(exporter) => exporter.extension(),
        }
    }
}

impl From<AbcExporter> for BlenderExporter {
    fn from(exporter: AbcExporter) -> Self {
        Self::Abc(exporter)
    }
}

impl From<DaeExporter> for BlenderExporter {
    fn from(exporter: DaeExporter) -> Self {
        Self::Dae(exporter)
    }
}

impl From<FbxExporter> for BlenderExporter {
    fn from(exporter: FbxExporter) -> Self {
        Self::Fbx(exporter)
    }
}

impl From<GltfExporter> for BlenderExporter {
    fn from(exporter: GltfExporter) -> Self {
        Self::Gltf(exporter)
    }
}

impl From<ObjExporter> for BlenderExporter {
    fn from(exporter: ObjExporter) -> Self {
        Self::Obj(exporter)
    }
}

impl From<PlyExporter> for BlenderExporter {
    fn from(exporter: PlyExporter) -> Self {
        Self::Ply(exporter)
    }
}

impl From<StlExporter> for BlenderExporter {
    fn from(exporter: StlExporter) -> Self {
        Self::Stl(exporter)
    }
}

impl From<UsdExporter> for BlenderExporter {
    fn from(exporter: UsdExporter) -> Self {
        Self::Usd(exporter)
    }
}

impl From<X3dExporter> for BlenderExporter {
    fn from(exporter: X3dExporter) -> Self {
        Self::X3d(exporter)
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.alembic_export>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct AbcExporter {
    pub check_existing: bool,
    pub start: i32,
    pub end: i32,
    pub xsamples: u32,
    pub gsamples: u32,
    pub sh_open: f32,
    pub sh_close: f32,
    pub selected: bool,
    pub visible_objects_only: bool,
    pub flatten: bool,
    pub uvs: bool,
    pub packuv: bool,
    pub normals: bool,
    pub vcolors: bool,
    pub orcos: bool,
    pub face_sets: bool,
    pub subdiv_schema: bool,
    pub apply_subdiv: bool,
    pub curves_as_mesh: bool,
    pub use_instancing: bool,
    pub global_scale: f32,
    pub triangulate: bool,
    #[builder(setter(into))]
    pub quad_method: String,
    #[builder(setter(into))]
    pub ngon_method: String,
    pub export_hair: bool,
    pub export_particles: bool,
    pub export_custom_properties: bool,
    pub as_background_job: bool,
    #[builder(setter(into))]
    pub evaluation_mode: String,
    pub init_scene_frame_range: bool,
}

impl Default for AbcExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            start: -2147483648,
            end: -2147483648,
            xsamples: 1,
            gsamples: 1,
            sh_open: 0.0,
            sh_close: 1.0,
            selected: false,
            visible_objects_only: false,
            flatten: false,
            uvs: true,
            packuv: true,
            normals: true,
            vcolors: false,
            orcos: true,
            face_sets: false,
            subdiv_schema: false,
            apply_subdiv: false,
            curves_as_mesh: false,
            use_instancing: true,
            global_scale: 1.0,
            triangulate: false,
            quad_method: "SHORTEST_DIAGONAL".to_string(),
            ngon_method: "BEAUTY".to_string(),
            export_hair: true,
            export_particles: true,
            export_custom_properties: true,
            as_background_job: false,
            evaluation_mode: "RENDER".to_string(),
            init_scene_frame_range: true,
        }
    }
}

impl From<AbcExporter> for AbcExporterBuilder {
    fn from(value: AbcExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            start: Some(value.start),
            end: Some(value.end),
            xsamples: Some(value.xsamples),
            gsamples: Some(value.gsamples),
            sh_open: Some(value.sh_open),
            sh_close: Some(value.sh_close),
            selected: Some(value.selected),
            visible_objects_only: Some(value.visible_objects_only),
            flatten: Some(value.flatten),
            uvs: Some(value.uvs),
            packuv: Some(value.packuv),
            normals: Some(value.normals),
            vcolors: Some(value.vcolors),
            orcos: Some(value.orcos),
            face_sets: Some(value.face_sets),
            subdiv_schema: Some(value.subdiv_schema),
            apply_subdiv: Some(value.apply_subdiv),
            curves_as_mesh: Some(value.curves_as_mesh),
            use_instancing: Some(value.use_instancing),
            global_scale: Some(value.global_scale),
            triangulate: Some(value.triangulate),
            quad_method: Some(value.quad_method),
            ngon_method: Some(value.ngon_method),
            export_hair: Some(value.export_hair),
            export_particles: Some(value.export_particles),
            export_custom_properties: Some(value.export_custom_properties),
            as_background_job: Some(value.as_background_job),
            evaluation_mode: Some(value.evaluation_mode),
            init_scene_frame_range: Some(value.init_scene_frame_range),
        }
    }
}

impl BlenderExport for AbcExporter {
    type BuilderType = AbcExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "wm", "alembic_export"];

    fn extension(&self) -> &str {
        "abc"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.collada_export>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct DaeExporter {
    pub check_existing: bool,
    #[builder(setter(into))]
    pub prop_bc_export_ui_section: String,
    pub apply_modifiers: bool,
    pub export_mesh_type: u32,
    #[builder(setter(into))]
    pub export_mesh_type_selection: String,
    #[builder(setter(into))]
    pub export_global_forward_selection: String,
    #[builder(setter(into))]
    pub export_global_up_selection: String,
    pub apply_global_orientation: bool,
    pub selected: bool,
    pub include_children: bool,
    pub include_armatures: bool,
    pub include_shapekeys: bool,
    pub deform_bones_only: bool,
    pub include_animations: bool,
    pub include_all_actions: bool,
    #[builder(setter(into))]
    pub export_animation_type_selection: String,
    pub sampling_rate: u32,
    pub keep_smooth_curves: bool,
    pub keep_keyframes: bool,
    pub keep_flat_curves: bool,
    pub active_uv_only: bool,
    pub use_texture_copies: bool,
    pub triangulate: bool,
    pub use_object_instantiation: bool,
    pub use_blender_profile: bool,
    pub sort_by_name: bool,
    pub export_object_transformation_type: u32,
    #[builder(setter(into))]
    pub export_object_transformation_type_selection: String,
    pub export_animation_transformation_type: u32,
    #[builder(setter(into))]
    pub export_animation_transformation_type_selection: String,
    pub open_sim: bool,
    pub limit_precision: bool,
    pub keep_bind_info: bool,
}

impl Default for DaeExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            prop_bc_export_ui_section: "main".to_string(),
            apply_modifiers: false,
            export_mesh_type: 0,
            export_mesh_type_selection: "view".to_string(),
            export_global_forward_selection: "Y".to_string(),
            export_global_up_selection: "Z".to_string(),
            apply_global_orientation: false,
            selected: false,
            include_children: false,
            include_armatures: false,
            include_shapekeys: false,
            deform_bones_only: false,
            include_animations: true,
            include_all_actions: true,
            export_animation_type_selection: "sample".to_string(),
            sampling_rate: 1,
            keep_smooth_curves: false,
            keep_keyframes: false,
            keep_flat_curves: false,
            active_uv_only: false,
            use_texture_copies: true,
            triangulate: true,
            use_object_instantiation: true,
            use_blender_profile: true,
            sort_by_name: false,
            export_object_transformation_type: 0,
            export_object_transformation_type_selection: "matrix".to_string(),
            export_animation_transformation_type: 0,
            export_animation_transformation_type_selection: "matrix".to_string(),
            open_sim: false,
            limit_precision: false,
            keep_bind_info: false,
        }
    }
}

impl From<DaeExporter> for DaeExporterBuilder {
    fn from(value: DaeExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            prop_bc_export_ui_section: Some(value.prop_bc_export_ui_section),
            apply_modifiers: Some(value.apply_modifiers),
            export_mesh_type: Some(value.export_mesh_type),
            export_mesh_type_selection: Some(value.export_mesh_type_selection),
            export_global_forward_selection: Some(value.export_global_forward_selection),
            export_global_up_selection: Some(value.export_global_up_selection),
            apply_global_orientation: Some(value.apply_global_orientation),
            selected: Some(value.selected),
            include_children: Some(value.include_children),
            include_armatures: Some(value.include_armatures),
            include_shapekeys: Some(value.include_shapekeys),
            deform_bones_only: Some(value.deform_bones_only),
            include_animations: Some(value.include_animations),
            include_all_actions: Some(value.include_all_actions),
            export_animation_type_selection: Some(value.export_animation_type_selection),
            sampling_rate: Some(value.sampling_rate),
            keep_smooth_curves: Some(value.keep_smooth_curves),
            keep_keyframes: Some(value.keep_keyframes),
            keep_flat_curves: Some(value.keep_flat_curves),
            active_uv_only: Some(value.active_uv_only),
            use_texture_copies: Some(value.use_texture_copies),
            triangulate: Some(value.triangulate),
            use_object_instantiation: Some(value.use_object_instantiation),
            use_blender_profile: Some(value.use_blender_profile),
            sort_by_name: Some(value.sort_by_name),
            export_object_transformation_type: Some(value.export_object_transformation_type),
            export_object_transformation_type_selection: Some(
                value.export_object_transformation_type_selection,
            ),
            export_animation_transformation_type: Some(value.export_animation_transformation_type),
            export_animation_transformation_type_selection: Some(
                value.export_animation_transformation_type_selection,
            ),
            open_sim: Some(value.open_sim),
            limit_precision: Some(value.limit_precision),
            keep_bind_info: Some(value.keep_bind_info),
        }
    }
}

impl BlenderExport for DaeExporter {
    type BuilderType = DaeExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "wm", "collada_export"];

    fn extension(&self) -> &str {
        "dae"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.fbxExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct FbxExporter {
    pub check_existing: bool,
    pub use_selection: bool,
    pub use_visible: bool,
    pub use_active_collection: bool,
    pub global_scale: f32,
    pub apply_unit_scale: bool,
    #[builder(setter(into))]
    pub apply_scale_options: String,
    pub use_space_transform: bool,
    pub bake_space_transform: bool,
    #[builder(setter(into))]
    pub object_types: std::collections::HashSet<String>,
    pub use_mesh_modifiers: bool,
    pub use_mesh_modifiers_render: bool,
    #[builder(setter(into))]
    pub mesh_smooth_type: String,
    #[builder(setter(into))]
    pub colors_type: String,
    pub prioritize_active_color: bool,
    pub use_subsurf: bool,
    pub use_mesh_edges: bool,
    pub use_tspace: bool,
    pub use_triangles: bool,
    pub use_custom_props: bool,
    pub add_leaf_bones: bool,
    #[builder(setter(into))]
    pub primary_bone_axis: String,
    #[builder(setter(into))]
    pub secondary_bone_axis: String,
    pub use_armature_deform_only: bool,
    #[builder(setter(into))]
    pub armature_nodetype: String,
    pub bake_anim: bool,
    pub bake_anim_use_all_bones: bool,
    pub bake_anim_use_nla_strips: bool,
    pub bake_anim_use_all_actions: bool,
    pub bake_anim_force_startend_keying: bool,
    pub bake_anim_step: f32,
    pub bake_anim_simplify_factor: f32,
    #[builder(setter(into))]
    pub path_mode: String,
    pub embed_textures: bool,
    #[builder(setter(into))]
    pub batch_mode: String,
    pub use_batch_own_dir: bool,
    pub use_metadata: bool,
    #[builder(setter(into))]
    pub axis_forward: String,
    #[builder(setter(into))]
    pub axis_up: String,
}

impl Default for FbxExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            use_selection: false,
            use_visible: false,
            use_active_collection: false,
            global_scale: 1.0,
            apply_unit_scale: true,
            apply_scale_options: "FBX_SCALE_NONE".to_string(),
            use_space_transform: true,
            bake_space_transform: false,
            object_types: std::collections::HashSet::from_iter([
                "ARMATURE".to_string(),
                "CAMERA".to_string(),
                "EMPTY".to_string(),
                "LIGHT".to_string(),
                "MESH".to_string(),
                "OTHER".to_string(),
            ]),
            use_mesh_modifiers: true,
            use_mesh_modifiers_render: true,
            mesh_smooth_type: "OFF".to_string(),
            colors_type: "SRGB".to_string(),
            prioritize_active_color: false,
            use_subsurf: false,
            use_mesh_edges: false,
            use_tspace: false,
            use_triangles: false,
            use_custom_props: false,
            add_leaf_bones: true,
            primary_bone_axis: "Y".to_string(),
            secondary_bone_axis: "X".to_string(),
            use_armature_deform_only: false,
            armature_nodetype: "NULL".to_string(),
            bake_anim: true,
            bake_anim_use_all_bones: true,
            bake_anim_use_nla_strips: true,
            bake_anim_use_all_actions: true,
            bake_anim_force_startend_keying: true,
            bake_anim_step: 1.0,
            bake_anim_simplify_factor: 1.0,
            path_mode: "AUTO".to_string(),
            embed_textures: false,
            batch_mode: "OFF".to_string(),
            use_batch_own_dir: true,
            use_metadata: true,
            axis_forward: "-Z".to_string(),
            axis_up: "Y".to_string(),
        }
    }
}

impl From<FbxExporter> for FbxExporterBuilder {
    fn from(value: FbxExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            use_selection: Some(value.use_selection),
            use_visible: Some(value.use_visible),
            use_active_collection: Some(value.use_active_collection),
            global_scale: Some(value.global_scale),
            apply_unit_scale: Some(value.apply_unit_scale),
            apply_scale_options: Some(value.apply_scale_options),
            use_space_transform: Some(value.use_space_transform),
            bake_space_transform: Some(value.bake_space_transform),
            object_types: Some(value.object_types),
            use_mesh_modifiers: Some(value.use_mesh_modifiers),
            use_mesh_modifiers_render: Some(value.use_mesh_modifiers_render),
            mesh_smooth_type: Some(value.mesh_smooth_type),
            colors_type: Some(value.colors_type),
            prioritize_active_color: Some(value.prioritize_active_color),
            use_subsurf: Some(value.use_subsurf),
            use_mesh_edges: Some(value.use_mesh_edges),
            use_tspace: Some(value.use_tspace),
            use_triangles: Some(value.use_triangles),
            use_custom_props: Some(value.use_custom_props),
            add_leaf_bones: Some(value.add_leaf_bones),
            primary_bone_axis: Some(value.primary_bone_axis),
            secondary_bone_axis: Some(value.secondary_bone_axis),
            use_armature_deform_only: Some(value.use_armature_deform_only),
            armature_nodetype: Some(value.armature_nodetype),
            bake_anim: Some(value.bake_anim),
            bake_anim_use_all_bones: Some(value.bake_anim_use_all_bones),
            bake_anim_use_nla_strips: Some(value.bake_anim_use_nla_strips),
            bake_anim_use_all_actions: Some(value.bake_anim_use_all_actions),
            bake_anim_force_startend_keying: Some(value.bake_anim_force_startend_keying),
            bake_anim_step: Some(value.bake_anim_step),
            bake_anim_simplify_factor: Some(value.bake_anim_simplify_factor),
            path_mode: Some(value.path_mode),
            embed_textures: Some(value.embed_textures),
            batch_mode: Some(value.batch_mode),
            use_batch_own_dir: Some(value.use_batch_own_dir),
            use_metadata: Some(value.use_metadata),
            axis_forward: Some(value.axis_forward),
            axis_up: Some(value.axis_up),
        }
    }
}

impl BlenderExport for FbxExporter {
    type BuilderType = FbxExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_scene", "fbx"];

    fn extension(&self) -> &str {
        "fbx"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.gltfExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct GltfExporter {
    pub check_existing: bool,
    #[builder(setter(into))]
    pub export_import_convert_lighting_mode: String,
    #[builder(setter(into))]
    pub gltf_export_id: String,
    #[builder(setter(into))]
    pub export_format: String,
    #[builder(setter(into))]
    pub ui_tab: String,
    #[builder(setter(into))]
    pub export_copyright: String,
    #[builder(setter(into))]
    pub export_image_format: String,
    #[builder(setter(into))]
    pub export_texture_dir: String,
    pub export_jpeg_quality: u32,
    pub export_keep_originals: bool,
    pub export_texcoords: bool,
    pub export_normals: bool,
    pub export_draco_mesh_compression_enable: bool,
    pub export_draco_mesh_compression_level: u32,
    pub export_draco_position_quantization: u32,
    pub export_draco_normal_quantization: u32,
    pub export_draco_texcoord_quantization: u32,
    pub export_draco_color_quantization: u32,
    pub export_draco_generic_quantization: u32,
    pub export_tangents: bool,
    #[builder(setter(into))]
    pub export_materials: String,
    pub export_original_specular: bool,
    pub export_colors: bool,
    pub export_attributes: bool,
    pub use_mesh_edges: bool,
    pub use_mesh_vertices: bool,
    pub export_cameras: bool,
    pub use_selection: bool,
    pub use_visible: bool,
    pub use_renderable: bool,
    pub use_active_collection_with_nested: bool,
    pub use_active_collection: bool,
    pub use_active_scene: bool,
    pub export_extras: bool,
    pub export_yup: bool,
    pub export_apply: bool,
    pub export_animations: bool,
    pub export_frame_range: bool,
    pub export_frame_step: u32,
    pub export_force_sampling: bool,
    #[builder(setter(into))]
    pub export_animation_mode: String,
    #[builder(setter(into))]
    pub export_nla_strips_merged_animation_name: String,
    pub export_def_bones: bool,
    pub export_hierarchy_flatten_bones: bool,
    pub export_optimize_animation_size: bool,
    pub export_optimize_animation_keep_anim_armature: bool,
    pub export_optimize_animation_keep_anim_object: bool,
    #[builder(setter(into))]
    pub export_negative_frame: String,
    pub export_anim_slide_to_zero: bool,
    pub export_bake_animation: bool,
    pub export_anim_single_armature: bool,
    pub export_reset_pose_bones: bool,
    pub export_current_frame: bool,
    pub export_rest_position_armature: bool,
    pub export_anim_scene_split_object: bool,
    pub export_skins: bool,
    pub export_all_influences: bool,
    pub export_morph: bool,
    pub export_morph_normal: bool,
    pub export_morph_tangent: bool,
    pub export_morph_animation: bool,
    pub export_morph_reset_sk_data: bool,
    pub export_lights: bool,
    pub export_nla_strips: bool,
    pub will_save_settings: bool,
}

impl Default for GltfExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            export_import_convert_lighting_mode: "SPEC".to_string(),
            gltf_export_id: "".to_string(),
            export_format: "GLB".to_string(),
            ui_tab: "GENERAL".to_string(),
            export_copyright: "".to_string(),
            export_image_format: "AUTO".to_string(),
            export_texture_dir: "".to_string(),
            export_jpeg_quality: 75,
            export_keep_originals: false,
            export_texcoords: true,
            export_normals: true,
            export_draco_mesh_compression_enable: false,
            export_draco_mesh_compression_level: 6,
            export_draco_position_quantization: 14,
            export_draco_normal_quantization: 10,
            export_draco_texcoord_quantization: 12,
            export_draco_color_quantization: 10,
            export_draco_generic_quantization: 12,
            export_tangents: false,
            export_materials: "EXPORT".to_string(),
            export_original_specular: false,
            export_colors: true,
            export_attributes: false,
            use_mesh_edges: false,
            use_mesh_vertices: false,
            export_cameras: false,
            use_selection: false,
            use_visible: false,
            use_renderable: false,
            use_active_collection_with_nested: true,
            use_active_collection: false,
            use_active_scene: false,
            export_extras: false,
            export_yup: true,
            export_apply: false,
            export_animations: true,
            export_frame_range: false,
            export_frame_step: 1,
            export_force_sampling: true,
            export_animation_mode: "ACTIONS".to_string(),
            export_nla_strips_merged_animation_name: "Animation".to_string(),
            export_def_bones: false,
            export_hierarchy_flatten_bones: false,
            export_optimize_animation_size: true,
            export_optimize_animation_keep_anim_armature: true,
            export_optimize_animation_keep_anim_object: false,
            export_negative_frame: "SLIDE".to_string(),
            export_anim_slide_to_zero: false,
            export_bake_animation: false,
            export_anim_single_armature: true,
            export_reset_pose_bones: true,
            export_current_frame: false,
            export_rest_position_armature: true,
            export_anim_scene_split_object: true,
            export_skins: true,
            export_all_influences: false,
            export_morph: true,
            export_morph_normal: true,
            export_morph_tangent: false,
            export_morph_animation: true,
            export_morph_reset_sk_data: true,
            export_lights: false,
            export_nla_strips: true,
            will_save_settings: false,
        }
    }
}

impl From<GltfExporter> for GltfExporterBuilder {
    fn from(value: GltfExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            export_import_convert_lighting_mode: Some(value.export_import_convert_lighting_mode),
            gltf_export_id: Some(value.gltf_export_id),
            export_format: Some(value.export_format),
            ui_tab: Some(value.ui_tab),
            export_copyright: Some(value.export_copyright),
            export_image_format: Some(value.export_image_format),
            export_texture_dir: Some(value.export_texture_dir),
            export_jpeg_quality: Some(value.export_jpeg_quality),
            export_keep_originals: Some(value.export_keep_originals),
            export_texcoords: Some(value.export_texcoords),
            export_normals: Some(value.export_normals),
            export_draco_mesh_compression_enable: Some(value.export_draco_mesh_compression_enable),
            export_draco_mesh_compression_level: Some(value.export_draco_mesh_compression_level),
            export_draco_position_quantization: Some(value.export_draco_position_quantization),
            export_draco_normal_quantization: Some(value.export_draco_normal_quantization),
            export_draco_texcoord_quantization: Some(value.export_draco_texcoord_quantization),
            export_draco_color_quantization: Some(value.export_draco_color_quantization),
            export_draco_generic_quantization: Some(value.export_draco_generic_quantization),
            export_tangents: Some(value.export_tangents),
            export_materials: Some(value.export_materials),
            export_original_specular: Some(value.export_original_specular),
            export_colors: Some(value.export_colors),
            export_attributes: Some(value.export_attributes),
            use_mesh_edges: Some(value.use_mesh_edges),
            use_mesh_vertices: Some(value.use_mesh_vertices),
            export_cameras: Some(value.export_cameras),
            use_selection: Some(value.use_selection),
            use_visible: Some(value.use_visible),
            use_renderable: Some(value.use_renderable),
            use_active_collection_with_nested: Some(value.use_active_collection_with_nested),
            use_active_collection: Some(value.use_active_collection),
            use_active_scene: Some(value.use_active_scene),
            export_extras: Some(value.export_extras),
            export_yup: Some(value.export_yup),
            export_apply: Some(value.export_apply),
            export_animations: Some(value.export_animations),
            export_frame_range: Some(value.export_frame_range),
            export_frame_step: Some(value.export_frame_step),
            export_force_sampling: Some(value.export_force_sampling),
            export_animation_mode: Some(value.export_animation_mode),
            export_nla_strips_merged_animation_name: Some(
                value.export_nla_strips_merged_animation_name,
            ),
            export_def_bones: Some(value.export_def_bones),
            export_hierarchy_flatten_bones: Some(value.export_hierarchy_flatten_bones),
            export_optimize_animation_size: Some(value.export_optimize_animation_size),
            export_optimize_animation_keep_anim_armature: Some(
                value.export_optimize_animation_keep_anim_armature,
            ),
            export_optimize_animation_keep_anim_object: Some(
                value.export_optimize_animation_keep_anim_object,
            ),
            export_negative_frame: Some(value.export_negative_frame),
            export_anim_slide_to_zero: Some(value.export_anim_slide_to_zero),
            export_bake_animation: Some(value.export_bake_animation),
            export_anim_single_armature: Some(value.export_anim_single_armature),
            export_reset_pose_bones: Some(value.export_reset_pose_bones),
            export_current_frame: Some(value.export_current_frame),
            export_rest_position_armature: Some(value.export_rest_position_armature),
            export_anim_scene_split_object: Some(value.export_anim_scene_split_object),
            export_skins: Some(value.export_skins),
            export_all_influences: Some(value.export_all_influences),
            export_morph: Some(value.export_morph),
            export_morph_normal: Some(value.export_morph_normal),
            export_morph_tangent: Some(value.export_morph_tangent),
            export_morph_animation: Some(value.export_morph_animation),
            export_morph_reset_sk_data: Some(value.export_morph_reset_sk_data),
            export_lights: Some(value.export_lights),
            export_nla_strips: Some(value.export_nla_strips),
            will_save_settings: Some(value.will_save_settings),
        }
    }
}

impl BlenderExport for GltfExporter {
    type BuilderType = GltfExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_scene", "gltf"];

    fn extension(&self) -> &str {
        match self.export_format.to_uppercase().as_str() {
            "GLB" => "glb",
            _ => "gltf",
        }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.objExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct ObjExporter {
    pub check_existing: bool,
    pub use_selection: bool,
    pub use_animation: bool,
    pub use_mesh_modifiers: bool,
    pub use_edges: bool,
    pub use_smooth_groups: bool,
    pub use_smooth_groups_bitflags: bool,
    pub use_normals: bool,
    pub use_uvs: bool,
    pub use_materials: bool,
    pub use_triangles: bool,
    pub use_nurbs: bool,
    pub use_vertex_groups: bool,
    pub use_blen_objects: bool,
    pub group_by_object: bool,
    pub group_by_material: bool,
    pub keep_vertex_order: bool,
    pub global_scale: f32,
    #[builder(setter(into))]
    pub path_mode: String,
    #[builder(setter(into))]
    pub axis_forward: String,
    #[builder(setter(into))]
    pub axis_up: String,
}

impl Default for ObjExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            use_selection: false,
            use_animation: false,
            use_mesh_modifiers: true,
            use_edges: true,
            use_smooth_groups: false,
            use_smooth_groups_bitflags: false,
            use_normals: true,
            use_uvs: true,
            use_materials: true,
            use_triangles: false,
            use_nurbs: false,
            use_vertex_groups: false,
            use_blen_objects: true,
            group_by_object: false,
            group_by_material: false,
            keep_vertex_order: false,
            global_scale: 1.0,
            path_mode: "AUTO".to_string(),
            axis_forward: "-Z".to_string(),
            axis_up: "Y".to_string(),
        }
    }
}

impl From<ObjExporter> for ObjExporterBuilder {
    fn from(value: ObjExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            use_selection: Some(value.use_selection),
            use_animation: Some(value.use_animation),
            use_mesh_modifiers: Some(value.use_mesh_modifiers),
            use_edges: Some(value.use_edges),
            use_smooth_groups: Some(value.use_smooth_groups),
            use_smooth_groups_bitflags: Some(value.use_smooth_groups_bitflags),
            use_normals: Some(value.use_normals),
            use_uvs: Some(value.use_uvs),
            use_materials: Some(value.use_materials),
            use_triangles: Some(value.use_triangles),
            use_nurbs: Some(value.use_nurbs),
            use_vertex_groups: Some(value.use_vertex_groups),
            use_blen_objects: Some(value.use_blen_objects),
            group_by_object: Some(value.group_by_object),
            group_by_material: Some(value.group_by_material),
            keep_vertex_order: Some(value.keep_vertex_order),
            global_scale: Some(value.global_scale),
            path_mode: Some(value.path_mode),
            axis_forward: Some(value.axis_forward),
            axis_up: Some(value.axis_up),
        }
    }
}

impl BlenderExport for ObjExporter {
    type BuilderType = ObjExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_scene", "obj"];

    fn extension(&self) -> &str {
        "obj"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_mesh.html#bpy.ops.export_mesh.plyExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct PlyExporter {
    pub check_existing: bool,
    pub use_ascii: bool,
    pub use_selection: bool,
    pub use_mesh_modifiers: bool,
    pub use_normals: bool,
    pub use_uv_coords: bool,
    pub use_colors: bool,
    pub global_scale: f32,
    #[builder(setter(into))]
    pub axis_forward: String,
    #[builder(setter(into))]
    pub axis_up: String,
}

impl Default for PlyExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            use_ascii: false,
            use_selection: false,
            use_mesh_modifiers: true,
            use_normals: true,
            use_uv_coords: true,
            use_colors: true,
            global_scale: 1.0,
            axis_forward: "Y".to_string(),
            axis_up: "Z".to_string(),
        }
    }
}

impl From<PlyExporter> for PlyExporterBuilder {
    fn from(value: PlyExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            use_ascii: Some(value.use_ascii),
            use_selection: Some(value.use_selection),
            use_mesh_modifiers: Some(value.use_mesh_modifiers),
            use_normals: Some(value.use_normals),
            use_uv_coords: Some(value.use_uv_coords),
            use_colors: Some(value.use_colors),
            global_scale: Some(value.global_scale),
            axis_forward: Some(value.axis_forward),
            axis_up: Some(value.axis_up),
        }
    }
}

impl BlenderExport for PlyExporter {
    type BuilderType = PlyExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_mesh", "ply"];

    fn extension(&self) -> &str {
        "ply"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_mesh.html#bpy.ops.export_mesh.stlExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct StlExporter {
    pub check_existing: bool,
    pub use_selection: bool,
    pub global_scale: f32,
    pub use_scene_unit: bool,
    pub ascii: bool,
    pub use_mesh_modifiers: bool,
    #[builder(setter(into))]
    pub batch_mode: String,
    // pub global_space: [[f32; 4]; 4],
    #[builder(setter(into))]
    pub axis_forward: String,
    #[builder(setter(into))]
    pub axis_up: String,
}

impl Default for StlExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            use_selection: false,
            global_scale: 1.0,
            use_scene_unit: false,
            ascii: false,
            use_mesh_modifiers: true,
            batch_mode: "OFF".to_string(),
            // global_space: [
            //     [0.0, 0.0, 0.0, 0.0],
            //     [0.0, 0.0, 0.0, 0.0],
            //     [0.0, 0.0, 0.0, 0.0],
            //     [0.0, 0.0, 0.0, 0.0],
            // ],
            axis_forward: "Y".to_string(),
            axis_up: "Z".to_string(),
        }
    }
}

impl From<StlExporter> for StlExporterBuilder {
    fn from(value: StlExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            use_selection: Some(value.use_selection),
            global_scale: Some(value.global_scale),
            use_scene_unit: Some(value.use_scene_unit),
            ascii: Some(value.ascii),
            use_mesh_modifiers: Some(value.use_mesh_modifiers),
            batch_mode: Some(value.batch_mode),
            // global_space: Some(value.global_space),
            axis_forward: Some(value.axis_forward),
            axis_up: Some(value.axis_up),
        }
    }
}

impl BlenderExport for StlExporter {
    type BuilderType = StlExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_mesh", "stl"];

    fn extension(&self) -> &str {
        "stl"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.usd_export>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct UsdExporter {
    pub check_existing: bool,
    pub selected_objects_only: bool,
    pub visible_objects_only: bool,
    pub export_animation: bool,
    pub export_hair: bool,
    pub export_uvmaps: bool,
    pub export_normals: bool,
    pub export_materials: bool,
    pub use_instancing: bool,
    #[builder(setter(into))]
    pub evaluation_mode: String,
    pub generate_preview_surface: bool,
    pub export_textures: bool,
    pub overwrite_textures: bool,
    pub relative_paths: bool,
    #[builder(setter(into))]
    pub root_prim_path: String,
}

impl Default for UsdExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            selected_objects_only: false,
            visible_objects_only: true,
            export_animation: false,
            export_hair: false,
            export_uvmaps: true,
            export_normals: true,
            export_materials: true,
            use_instancing: false,
            evaluation_mode: "RENDER".to_string(),
            generate_preview_surface: true,
            export_textures: true,
            overwrite_textures: false,
            relative_paths: true,
            root_prim_path: "".to_string(),
        }
    }
}

impl From<UsdExporter> for UsdExporterBuilder {
    fn from(value: UsdExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            selected_objects_only: Some(value.selected_objects_only),
            visible_objects_only: Some(value.visible_objects_only),
            export_animation: Some(value.export_animation),
            export_hair: Some(value.export_hair),
            export_uvmaps: Some(value.export_uvmaps),
            export_normals: Some(value.export_normals),
            export_materials: Some(value.export_materials),
            use_instancing: Some(value.use_instancing),
            evaluation_mode: Some(value.evaluation_mode),
            generate_preview_surface: Some(value.generate_preview_surface),
            export_textures: Some(value.export_textures),
            overwrite_textures: Some(value.overwrite_textures),
            relative_paths: Some(value.relative_paths),
            root_prim_path: Some(value.root_prim_path),
        }
    }
}

impl BlenderExport for UsdExporter {
    type BuilderType = UsdExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "wm", "usd_export"];

    fn extension(&self) -> &str {
        "usdc"
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_scene.html#bpy.ops.export_scene.x3dExporter>
#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct X3dExporter {
    pub check_existing: bool,
    pub use_selection: bool,
    pub use_mesh_modifiers: bool,
    pub use_triangulate: bool,
    pub use_normals: bool,
    pub use_compress: bool,
    pub use_hierarchy: bool,
    pub name_decorations: bool,
    pub use_h3d: bool,
    pub global_scale: f32,
    #[builder(setter(into))]
    pub path_mode: String,
    #[builder(setter(into))]
    pub axis_forward: String,
    #[builder(setter(into))]
    pub axis_up: String,
}

impl Default for X3dExporter {
    fn default() -> Self {
        Self {
            check_existing: true,
            use_selection: false,
            use_mesh_modifiers: true,
            use_triangulate: false,
            use_normals: false,
            use_compress: false,
            use_hierarchy: true,
            name_decorations: true,
            use_h3d: false,
            global_scale: 1.0,
            path_mode: "AUTO".to_string(),
            axis_forward: "Z".to_string(),
            axis_up: "Y".to_string(),
        }
    }
}

impl From<X3dExporter> for X3dExporterBuilder {
    fn from(value: X3dExporter) -> Self {
        Self {
            check_existing: Some(value.check_existing),
            use_selection: Some(value.use_selection),
            use_mesh_modifiers: Some(value.use_mesh_modifiers),
            use_triangulate: Some(value.use_triangulate),
            use_normals: Some(value.use_normals),
            use_compress: Some(value.use_compress),
            use_hierarchy: Some(value.use_hierarchy),
            name_decorations: Some(value.name_decorations),
            use_h3d: Some(value.use_h3d),
            global_scale: Some(value.global_scale),
            path_mode: Some(value.path_mode),
            axis_forward: Some(value.axis_forward),
            axis_up: Some(value.axis_up),
        }
    }
}

impl BlenderExport for X3dExporter {
    type BuilderType = X3dExporterBuilder;
    const FN_MODULE_PATH: &'static [&'static str] = &["ops", "export_scene", "x3d"];

    fn extension(&self) -> &str {
        "x3d"
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::utils::read_factory_settings;
    use super::*;
    use pyo3::{types::PyDict, Py, Python};
    use std::path::Path;
    use tempfile::tempdir;

    pub(crate) fn export() -> Result<()> {
        // Arrange
        read_factory_settings(false)?;

        // Act + Assert
        export_default()?;
        export_enum()?;
        export_builder()?;
        export_invalid_filepath();

        fn export_default() -> Result<()> {
            // Arrange
            let dir = tempdir().unwrap();
            let dirpath = dir.path();

            fn test_with<T: BlenderExport>(dirpath: &Path) -> Result<()> {
                // Arrange
                let exporter = T::default();
                let filepath = dirpath.join(format!("test.{}", exporter.extension()));

                // Act
                let result_filepath = exporter.export(&filepath)?;

                // Assert
                assert_eq!(result_filepath, filepath);

                Ok(())
            }
            test_with::<AbcExporter>(dirpath)?;
            test_with::<DaeExporter>(dirpath)?;
            test_with::<FbxExporter>(dirpath)?;
            test_with::<GltfExporter>(dirpath)?;
            test_with::<ObjExporter>(dirpath)?;
            test_with::<PlyExporter>(dirpath)?;
            test_with::<StlExporter>(dirpath)?;
            test_with::<UsdExporter>(dirpath)?;
            test_with::<X3dExporter>(dirpath)?;

            Ok(())
        }

        fn export_enum() -> Result<()> {
            // Arrange
            let dir = tempdir().unwrap();
            let dirpath = dir.path();
            let filepath = dirpath.join("test");

            // Act
            BlenderExporter::export_with::<AbcExporter, _>(&filepath)?;
            BlenderExporter::export_with::<DaeExporter, _>(&filepath)?;
            BlenderExporter::export_with::<FbxExporter, _>(&filepath)?;
            BlenderExporter::new::<GltfExporter>().export(&filepath)?;
            BlenderExporter::new::<ObjExporter>().export(&filepath)?;
            BlenderExporter::new::<PlyExporter>().export(&filepath)?;
            BlenderExporter::Stl(StlExporter::default()).export(&filepath)?;
            BlenderExporter::Usd(UsdExporter::builder().build()?).export(&filepath)?;
            BlenderExporter::X3d(X3dExporter::default()).export(&filepath)?;

            Ok(())
        }

        fn export_builder() -> Result<()> {
            // Arrange
            let dir = tempdir().unwrap();
            let dirpath = dir.path();
            let filepath = dirpath.join("test");

            // Act + Assert
            let exporter = AbcExporter::builder().selected(false).build()?;
            assert_eq!(exporter.selected, false);
            exporter.export(&filepath)?;

            let exporter = DaeExporter::builder().triangulate(false).build()?;
            assert_eq!(exporter.triangulate, false);
            exporter.export(&filepath)?;

            let exporter = FbxExporter::builder().global_scale(2.0).build()?;
            assert_eq!(exporter.global_scale, 2.0);
            exporter.export(&filepath)?;

            let exporter = GltfExporter::builder().export_lights(true).build()?;
            assert_eq!(exporter.export_lights, true);
            exporter.export(&filepath)?;

            let exporter = ObjExporter::builder().use_edges(false).build()?;
            assert_eq!(exporter.use_edges, false);
            exporter.export(&filepath)?;

            let exporter = PlyExporter::builder().use_ascii(true).build()?;
            assert_eq!(exporter.use_ascii, true);
            exporter.export(&filepath)?;

            let exporter = StlExporter::builder().use_scene_unit(true).build()?;
            assert_eq!(exporter.use_scene_unit, true);
            exporter.export(&filepath)?;

            let exporter = UsdExporter::builder().export_hair(true).build()?;
            assert_eq!(exporter.export_hair, true);
            exporter.export(&filepath)?;

            let exporter = X3dExporter::builder().use_hierarchy(false).build()?;
            assert_eq!(exporter.use_hierarchy, false);
            exporter.export(&filepath)?;

            Ok(())
        }

        fn export_invalid_filepath() {
            // Arrange
            let dir = tempdir().unwrap();
            let dirpath = dir.path();

            // Act + Assert (default with invalid filepath - existing directory)
            let result = BlenderExporter::export_with::<AbcExporter, _>(&dirpath);
            assert!(result.is_err());

            // Act + Assert (default with invalid filepath - incorrect extension)
            let filepath = dirpath.join("test.txt");
            let result = BlenderExporter::export_with::<AbcExporter, _>(&filepath);
            assert!(result.is_err());
        }

        Ok(())
    }

    #[test]
    fn struct_into_pydict() -> Result<()> {
        fn test_with<T: BlenderExport>() -> Result<()> {
            // Arrange
            let exporter = T::default();

            // Act
            let pydict: Py<PyDict> = exporter.into();

            // Assert
            let value: bool = Python::with_gil(|py| -> Result<bool> {
                Ok(pydict
                    .as_ref(py)
                    .get_item(intern!(py, "check_existing"))
                    .unwrap()
                    .extract()?)
            })?;
            assert_eq!(value, true);
            Ok(())
        }
        test_with::<AbcExporter>()?;
        test_with::<DaeExporter>()?;
        test_with::<FbxExporter>()?;
        test_with::<GltfExporter>()?;
        test_with::<ObjExporter>()?;
        test_with::<PlyExporter>()?;
        test_with::<StlExporter>()?;
        test_with::<UsdExporter>()?;
        test_with::<X3dExporter>()?;

        Ok(())
    }
}
