//! Generate peg-in-hole modules.

use blr::prelude::*;
use pyo3::prelude::*;

fn main() {
    let blend_project = BlendProject::empty().unwrap();

    Python::with_gil(|py| {
        // Load geometry nodes
        blr::utils::python::run_bpy_code(
            py,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/nodes/module_blank.py"
            )),
        )
        .unwrap();
        blr::utils::python::run_bpy_code(
            py,
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/nodes/module_hole.py")),
        )
        .unwrap();
        blr::utils::python::run_bpy_code(
            py,
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/nodes/module_peg.py")),
        )
        .unwrap();

        // Peg
        let mut peg_module_object =
            blr::Object::new_mesh(py, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
        let mut peg_module_mesh = blr::Mesh::try_from(&peg_module_object).unwrap();

        peg_module_object.set_name(py, "peg").unwrap();
        peg_module_mesh.set_name(py, "peg_mesh").unwrap();

        let mut modifier_module_peg =
            blr::modifiers::NodesModifier::new(py, &peg_module_object, "AssemblyModulePeg")
                .unwrap();
        modifier_module_peg
            .set_node_group_to(py, "AssemblyModulePeg")
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "profile_p_circle", 0.0)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "profile_n_vertices_circle", 0)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "profile_n_vertices_ngon_min", 6)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "profile_n_vertices_ngon_max", 6)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "radius_min", 0.02)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "radius_max", 0.02)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "height_min", 0.05)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "height_max", 0.05)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "aspect_ratio_min", 1.0)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "aspect_ratio_max", 1.0)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "taper_factor_min", 0.05)
            .unwrap();
        modifier_module_peg
            .set_input_attribute(py, "taper_factor_max", 0.05)
            .unwrap();

        let _modifier_triangulate_peg =
            blr::modifiers::TriangulateModifier::new(py, &peg_module_object, "TriangulateModifier")
                .unwrap();

        // Hole
        let mut hole_module_object =
            blr::Object::new_mesh(py, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
        let mut hole_module_mesh = blr::Mesh::try_from(&hole_module_object).unwrap();

        hole_module_object.set_name(py, "hole").unwrap();
        hole_module_mesh.set_name(py, "hole_mesh").unwrap();

        let mut modifier_module_blank =
            blr::modifiers::NodesModifier::new(py, &hole_module_object, "AssemblyModuleBlank")
                .unwrap();
        modifier_module_blank
            .set_node_group_to(py, "AssemblyModuleBlank")
            .unwrap();
        modifier_module_blank
            .set_input_attribute(py, "module_size", 1.0)
            .unwrap();
        modifier_module_blank
            .set_input_attribute(py, "module_thickness", 0.003)
            .unwrap();
        modifier_module_blank
            // .set_input_attribute(py, "module_size_tolerance", 0.001)
            .set_input_attribute(py, "module_size_tolerance", 0.0)
            .unwrap();
        modifier_module_blank
            .set_input_attribute(py, "holes_enable", false)
            .unwrap();

        let mut modifier_module_hole =
            blr::modifiers::NodesModifier::new(py, &hole_module_object, "AssemblyModuleHole")
                .unwrap();
        modifier_module_hole
            .set_node_group_to(py, "AssemblyModuleHole")
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "peg", &peg_module_object)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_depth_factor_min", 0.6)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_depth_factor_max", 0.6)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_position_offset_min", [0.0, 0.0, 0.0])
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_position_offset_max", [0.0, 0.0, 0.0])
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_orientation_offset_min", [0.0, 0.0, 0.0])
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_orientation_offset_max", [0.0, 0.0, 0.0])
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_insertion_angle_min", 0.0)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_insertion_angle_max", 0.0)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "hole_size_tolerance", 0.001)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "wall_thickness", 0.003)
            .unwrap();

        let _modifier_triangulate_hole = blr::modifiers::TriangulateModifier::new(
            py,
            &hole_module_object,
            "TriangulateModifier",
        )
        .unwrap();

        modifier_module_hole
            .set_output_attribute_name(py, "entrance_position", "entrance_position")
            .unwrap();
        modifier_module_hole
            .set_output_attribute_name(py, "entrance_orientation", "entrance_orientation")
            .unwrap();
        modifier_module_hole
            .set_output_attribute_name(py, "bottom_position", "bottom_position")
            .unwrap();
        modifier_module_hole
            .set_output_attribute_name(py, "bottom_orientation", "bottom_orientation")
            .unwrap();

        let mut empty_entrance =
            blr::Object::new_empty(py, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
        empty_entrance.set_name(py, "entrance").unwrap();
        empty_entrance.set_parent(py, &hole_module_object).unwrap();
        let mut empty_bottom =
            blr::Object::new_empty(py, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
        empty_bottom.set_name(py, "bottom").unwrap();
        empty_bottom.set_parent(py, &hole_module_object).unwrap();

        const SEED: isize = 0;
        let mesh_path_hole = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets_known")
            .join("meshes")
            .join("peg_in_hole_module_hole.usdc".to_string());
        println!("Exporting '{}' ...", mesh_path_hole.display());

        modifier_module_peg
            .set_input_attribute(py, "random_seed", SEED)
            .unwrap();
        modifier_module_hole
            .set_input_attribute(py, "random_seed", SEED)
            .unwrap();

        // Trigger recalculation of the modifiers via update
        peg_module_mesh.update(py, true, true).unwrap();
        hole_module_mesh.update(py, true, true).unwrap();

        let entrance_position: [f32; 3] = hole_module_mesh
            .get_output_attribute_data(py, "entrance_position")
            .unwrap()
            .into_py(py)
            .extract(py)
            .unwrap();
        let entrance_orientation: [f32; 3] = hole_module_mesh
            .get_output_attribute_data(py, "entrance_orientation")
            .unwrap()
            .into_py(py)
            .extract(py)
            .unwrap();
        empty_entrance.set_location(py, entrance_position).unwrap();
        empty_entrance
            .set_rotation_euler(py, entrance_orientation)
            .unwrap();

        let bottom_position: [f32; 3] = hole_module_mesh
            .get_output_attribute_data(py, "bottom_position")
            .unwrap()
            .into_py(py)
            .extract(py)
            .unwrap();
        let bottom_orientation: [f32; 3] = hole_module_mesh
            .get_output_attribute_data(py, "bottom_orientation")
            .unwrap()
            .into_py(py)
            .extract(py)
            .unwrap();
        empty_bottom.set_location(py, bottom_position).unwrap();
        empty_bottom
            .set_rotation_euler(py, bottom_orientation)
            .unwrap();

        // Select the hole module
        bpy::ops::object::select_all("DESELECT").unwrap();
        hole_module_object.select_set(py, true, None).unwrap();
        empty_entrance.select_set(py, true, None).unwrap();
        empty_bottom.select_set(py, true, None).unwrap();
        // Export hole as USD
        let mesh_path_hole = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets_known")
            .join("meshes")
            .join("peg_in_hole_module_hole.usdc".to_string());
        blend_project
            .export(
                blr::export::UsdExporterBuilder::default()
                    .selected_objects_only(true)
                    .use_instancing(true)
                    .export_materials(false)
                    .root_prim_path("/")
                    .build(),
                mesh_path_hole,
            )
            .unwrap();
        // Select the peg module
        bpy::ops::object::select_all("DESELECT").unwrap();
        peg_module_object.select_set(py, true, None).unwrap();
        // Export peg as USD
        let mesh_path_peg = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets_known")
            .join("meshes")
            .join("peg_in_hole_module_peg.usdc".to_string());
        blend_project
            .export(
                blr::export::UsdExporterBuilder::default()
                    .selected_objects_only(true)
                    .use_instancing(true)
                    .export_materials(false)
                    .root_prim_path("/")
                    .build(),
                mesh_path_peg,
            )
            .unwrap();
    });
}
