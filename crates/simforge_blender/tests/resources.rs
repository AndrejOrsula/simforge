//! `blender:operations` schema 2: resource references and digests, named materials and
//! request seeds, checked before Blender mutation.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;

use blr::pyo3::exceptions::PyRuntimeError;
use blr::pyo3::prelude::*;
use blr::pyo3::types::PyDict;
use blr::{BlendProject, BlenderSession};
use simforge_blender::BlenderGenerator;
use simforge_blender::resources::{self, OPERATIONS_EXTENSION};
use simforge_core::{
    AssetKind, AssetRecipe, CancellationToken, GenerationLimits, GenerationRequest, Generator,
    GeometrySource, Material, Mesh, ObjectSpec, OutputFormat, Seed,
};

#[test]
fn resource_extension_rejects_unknown_resource_references() {
    let mut recipe = AssetRecipe::cube("object", [1.0; 3]);
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 2,
        "resources": {"library": {"path":"missing.blend", "blake3":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "dependencies":[]}},
        "objects": {"object":{"modifiers":[{"kind":"geometry_nodes","resource":"absent","group":"g"}]}}
    }));
    let error = resources::parse_operations(&recipe)
        .expect_err("unknown resource reference must be rejected")
        .to_string();
    assert!(error.contains("missing Blender resource"));
}

#[test]
fn resource_digest_is_checked_before_blender_mutation() {
    let dir = tempfile::tempdir().expect("resource tempdir");
    let path = dir.path().join("fixture.blend");
    fs::write(&path, b"self-contained fixture").expect("write fixture");
    let mut recipe = AssetRecipe::cube("object", [1.0; 3]);
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 2,
        "resources": {"library": {"path":path, "blake3":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "dependencies":[]}},
        "objects": {}
    }));
    let error = resources::validate(&recipe)
        .expect_err("mismatched resource digest must be rejected")
        .to_string();
    assert!(
        error.contains("digest mismatch"),
        "unexpected validation error: {error}"
    );
}

fn schema_two_operations() -> serde_json::Value {
    serde_json::json!({
        "schema_version": 2,
        "resources": {"lib": {
            "path": "lib.blend",
            "blake3": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "dependencies": []
        }},
        "materials": {
            "panel": {"kind": "shader_group", "resource": "lib", "group": "PanelShader",
                      "inputs": {"Color": {"kind": "color", "value": [0.1, 0.1, 0.1, 1.0]}}},
            "gold": {"kind": "library", "resource": "lib", "material": "Gold"}
        },
        "objects": {"object": {
            "modifiers": [{"kind": "geometry_nodes", "resource": "lib", "group": "Generator", "inputs": {
                "Seed": {"kind": "request_seed"},
                "Panel": {"kind": "named_material", "value": "panel"}
            }}],
            "material": {"kind": "named", "material": "gold"}
        }}
    })
}

#[test]
fn operations_schema_two_parses_named_materials_and_request_seed() {
    let mut recipe = AssetRecipe::cube("object", [1.0; 3]);
    recipe
        .extensions
        .insert(OPERATIONS_EXTENSION.into(), schema_two_operations());
    let operations = resources::parse_operations(&recipe)
        .expect("schema 2 operations parse")
        .expect("operations extension is present");
    assert_eq!(
        operations.schema_version,
        resources::OPERATIONS_SCHEMA_VERSION
    );
    assert_eq!(operations.materials.len(), 2);
    let round_trip = serde_json::to_value(&operations).expect("serialize operations");
    recipe
        .extensions
        .insert(OPERATIONS_EXTENSION.into(), round_trip);
    resources::parse_operations(&recipe).expect("serialized operations parse");
}

#[test]
fn operations_schema_two_rejects_old_versions_and_invalid_named_materials() {
    type Edit = fn(&mut serde_json::Value);
    let cases: [(Edit, &str); 10] = [
        (
            |v| {
                v["schema_version"] = serde_json::json!(1);
            },
            "schema version 1",
        ),
        (
            |v| {
                v["schema_version"] = serde_json::json!(3);
            },
            "schema version 3",
        ),
        (
            |v| {
                v["objects"]["object"]["modifiers"][0]["inputs"]["Panel"]["value"] =
                    serde_json::json!("absent");
            },
            "missing named material",
        ),
        (
            |v| {
                v["objects"]["object"]["material"]["material"] = serde_json::json!("absent");
            },
            "missing named material",
        ),
        (
            |v| {
                v["materials"]["unused"] =
                    serde_json::json!({"kind": "library", "resource": "lib", "material": "Unused"});
            },
            "is not referenced",
        ),
        (
            |v| {
                v["materials"]["gold"] = serde_json::json!({"kind": "named", "material": "panel"});
            },
            "must be a library or shader_group source",
        ),
        (
            |v| {
                v["materials"]["gold"]["resource"] = serde_json::json!("absent");
            },
            "missing Blender resource",
        ),
        (
            |v| {
                v["materials"][""] =
                    serde_json::json!({"kind": "library", "resource": "lib", "material": "X"});
            },
            "must not be empty",
        ),
        (
            |v| {
                v["objects"]["object"]["modifiers"][0]["inputs"]["Seed"] =
                    serde_json::json!({"kind": "request_seed", "offset": 1});
            },
            "invalid blender:operations extension",
        ),
        (
            |v| {
                v["unknown"] = serde_json::json!(true);
            },
            "invalid blender:operations extension",
        ),
    ];
    let mut recipe = AssetRecipe::cube("object", [1.0; 3]);
    for (edit, expected) in cases {
        let mut operations = schema_two_operations();
        edit(&mut operations);
        recipe
            .extensions
            .insert(OPERATIONS_EXTENSION.into(), operations);
        let error = resources::parse_operations(&recipe)
            .expect_err("invalid schema 2 operations must be rejected")
            .to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error}"
        );
    }
}

/// Runs only in the pinned Blender 5.3.0 runtime. The fixture and its consumer share one process;
/// only datablocks are serialized in the `.blend` resource.
#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
// Keep fixture construction, application, and postconditions together as one Blender lifecycle.
#[allow(clippy::too_many_lines)]
fn live_appends_parameterized_group_applies_ordered_modifiers_and_shader_material() {
    Python::initialize();
    Python::attach(|py| -> PyResult<()> {
        let session = BlenderSession::from_attached(py).map_err(|e| PyErr::new::<PyRuntimeError, _>(e.to_string()))?;
        let fixture = tempfile::tempdir().expect("fixture tempdir");
        let blend_path = fixture.path().join("resources.blend");
        let dependency_path = fixture.path().join("texture.data");
        fs::write(&dependency_path, b"declared external dependency").expect("write dependency");
        let project = BlendProject::empty(&session).expect("empty project");
        let (scale_id, geometry_material_id, glass_material_id, shader_value_id, shader_output_id) = session.run(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let group = bpy.getattr("data")?.getattr("node_groups")?.call_method1("new", ("ScaleGeometry", "GeometryNodeTree"))?;
            group.setattr("use_fake_user", true)?;
            let interface = group.getattr("interface")?;
            add_socket(py, &interface, "Geometry", "INPUT", "NodeSocketGeometry")?;
            let scale_id = add_socket(py, &interface, "Scale", "INPUT", "NodeSocketVector")?;
            // This display alias equals another socket's stable identifier. Stable IDs win.
            add_socket(py, &interface, &scale_id, "INPUT", "NodeSocketVector")?;
            let geometry_material_id = add_socket(py, &interface, "CoreMaterial", "INPUT", "NodeSocketMaterial")?;
            // Receives a recipe material that no object uses, so it is built only for this input.
            let glass_material_id = add_socket(py, &interface, "GlassMaterial", "INPUT", "NodeSocketMaterial")?;
            add_socket(py, &interface, "Geometry", "OUTPUT", "NodeSocketGeometry")?;
            let nodes = group.getattr("nodes")?;
            let links = group.getattr("links")?;
            let input = nodes.call_method1("new", ("NodeGroupInput",))?;
            let set_material = nodes.call_method1("new", ("GeometryNodeSetMaterial",))?;
            let transform = nodes.call_method1("new", ("GeometryNodeTransform",))?;
            let output = nodes.call_method1("new", ("NodeGroupOutput",))?;
            links.call_method1("new", (input.getattr("outputs")?.get_item("Geometry")?, set_material.getattr("inputs")?.get_item("Geometry")?))?;
            links.call_method1("new", (input.getattr("outputs")?.get_item("CoreMaterial")?, set_material.getattr("inputs")?.get_item("Material")?))?;
            links.call_method1("new", (set_material.getattr("outputs")?.get_item("Geometry")?, transform.getattr("inputs")?.get_item("Geometry")?))?;
            links.call_method1("new", (input.getattr("outputs")?.get_item("Scale")?, transform.getattr("inputs")?.get_item("Scale")?))?;
            links.call_method1("new", (transform.getattr("outputs")?.get_item("Geometry")?, output.getattr("inputs")?.get_item("Geometry")?))?;

            let shader = bpy.getattr("data")?.getattr("node_groups")?.call_method1("new", ("SimpleSurface", "ShaderNodeTree"))?;
            shader.setattr("use_fake_user", true)?;
            let shader_interface = shader.getattr("interface")?;
            let shader_value_id = add_socket(py, &shader_interface, "Value", "INPUT", "NodeSocketFloat")?;
            // Exercise identifier-based instance lookup when another socket uses this identifier
            // as its display name.
            add_socket(py, &shader_interface, &shader_value_id, "INPUT", "NodeSocketFloat")?;
            // A float output precedes the shader output and shares its display name. Resolution
            // must use the shader interface's stable identifier to select the correct socket.
            add_socket(py, &shader_interface, "Shader", "OUTPUT", "NodeSocketFloat")?;
            let shader_output_id = add_socket(py, &shader_interface, "Shader", "OUTPUT", "NodeSocketShader")?;
            let shader_nodes = shader.getattr("nodes")?;
            let shader_links = shader.getattr("links")?;
            let principled = shader_nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
            let group_output = shader_nodes.call_method1("new", ("NodeGroupOutput",))?;
            let group_shader_input = group_output.getattr("inputs")?.try_iter()?.find_map(|socket| {
                let socket = socket.ok()?;
                (socket.getattr("identifier").ok()?.extract::<String>().ok()? == shader_output_id)
                    .then_some(socket)
            }).expect("shader group output input has stable identifier");
            shader_links.call_method1("new", (principled.getattr("outputs")?.get_item("BSDF")?, group_shader_input))?;

            let library_material = bpy.getattr("data")?.getattr("materials")?.call_method1("new", ("LibrarySurface",))?;
            library_material.setattr("use_fake_user", true)?;
            let collision_material = bpy.getattr("data")?.getattr("materials")?.call_method1("new", ("shader:SimpleSurface",))?;
            collision_material.setattr("use_fake_user", true)?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("filepath", blend_path.to_string_lossy().as_ref())?;
            bpy.getattr("ops")?.getattr("wm")?.call_method("save_as_mainfile", (), Some(&kwargs))?;
            drop((library_material, project));
            Ok((scale_id, geometry_material_id, glass_material_id, shader_value_id, shader_output_id))
        }).expect("build and save self-contained resource");

        // Re-open a clean scene, add the recipe object, then apply resources to that object.
        let project = BlendProject::empty(&session).expect("reset scene");
        session.run(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let mesh = bpy.getattr("data")?.getattr("meshes")?.call_method1("new", ("CubeMesh",))?;
            let verts = vec![vec![-0.5f32,-0.5,-0.5],vec![0.5,-0.5,-0.5],vec![0.5,0.5,-0.5],vec![-0.5,0.5,-0.5],vec![-0.5,-0.5,0.5],vec![0.5,-0.5,0.5],vec![0.5,0.5,0.5],vec![-0.5,0.5,0.5]];
            let faces = vec![vec![0,1,2,3],vec![4,7,6,5],vec![0,4,5,1],vec![1,5,6,2],vec![2,6,7,3],vec![4,0,3,7]];
            mesh.call_method1("from_pydata", (verts, Vec::<Vec<i32>>::new(), faces))?;
            let object = bpy.getattr("data")?.getattr("objects")?.call_method1("new", ("z-asset", mesh.clone()))?;
            bpy.getattr("context")?.getattr("collection")?.getattr("objects")?.call_method1("link", (&object,))?;
            let second_mesh = mesh.call_method0("copy")?;
            let second = bpy.getattr("data")?.getattr("objects")?.call_method1("new", ("a-material-object", second_mesh))?;
            bpy.getattr("context")?.getattr("collection")?.getattr("objects")?.call_method1("link", (&second,))?;
            let third_mesh = mesh.call_method0("copy")?;
            let third = bpy.getattr("data")?.getattr("objects")?.call_method1("new", ("b-collision-object", third_mesh))?;
            bpy.getattr("context")?.getattr("collection")?.getattr("objects")?.call_method1("link", (&third,))?;
            let core_material = bpy.getattr("data")?.getattr("materials")?.call_method1("new", ("CoreRecipeMaterial",))?;
            mesh.getattr("materials")?.call_method1("append", (&core_material,))?;
            second.getattr("data")?.getattr("materials")?.call_method1("append", (&core_material,))?;
            third.getattr("data")?.getattr("materials")?.call_method1("append", (&core_material,))?;
            Ok(())
        }).expect("create core object");

        let digest = blake3::hash(&fs::read(&blend_path).expect("read resource")).to_hex().to_string();
        let mut objects = Vec::new();
        for name in ["a-material-object", "b-collision-object", "z-asset"] {
            let mut object = ObjectSpec::new(
                name,
                GeometrySource::Mesh {
                    mesh: Mesh::new(Vec::new(), Vec::new()),
                },
            );
            object.material = Some("core".into());
            objects.push(object);
        }
        let mut recipe = AssetRecipe::new("resource-test", AssetKind::Model, "blender", objects);
        recipe
            .materials
            .insert("core".into(), Material::default());
        let glass = Material {
            base_color: [0.2, 0.4, 0.6, 0.25],
            metallic: 0.1,
            roughness: 0.3,
        };
        recipe.materials.insert("glass".into(), glass);
        let mut operations = serde_json::json!({
            "schema_version":2,
            "resources":{"lib":{"path":blend_path,"blake3":digest,"dependencies":[dependency_path]}},
            "objects":{"z-asset":{
                "modifiers":[{"kind":"triangulate"},{"kind":"geometry_nodes","resource":"lib","group":"ScaleGeometry","inputs":{}}],
                "material":{"kind":"shader_group","resource":"lib","group":"SimpleSurface","inputs":{}}
            },"a-material-object":{"material":{"kind":"library","resource":"lib","material":"LibrarySurface"}},"b-collision-object":{"material":{"kind":"library","resource":"lib","material":"shader:SimpleSurface"}}}
        });
        operations["objects"]["z-asset"]["modifiers"][1]["inputs"][scale_id] = serde_json::json!({"kind":"vector","value":[2.0,2.0,2.0]});
        operations["objects"]["z-asset"]["modifiers"][1]["inputs"][geometry_material_id.clone()] = serde_json::json!({"kind":"material","value":"core"});
        operations["objects"]["z-asset"]["modifiers"][1]["inputs"][glass_material_id.clone()] = serde_json::json!({"kind":"material","value":"glass"});
        operations["objects"]["z-asset"]["material"]["inputs"][shader_value_id.clone()] = serde_json::json!({"kind":"float","value":0.25});
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), operations);
        resources::validate(&recipe).expect("valid resource digest and extension");
        assert!(resources::input_files(&recipe).expect("declared input closure").contains(&dependency_path));
        let mut bad_digest = recipe.clone();
        bad_digest.extensions.get_mut(OPERATIONS_EXTENSION).expect("operations extension exists")["resources"]["lib"]["blake3"] = serde_json::json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert!(resources::validate(&bad_digest).expect_err("mutated digest must be rejected").to_string().contains("digest mismatch"));
        resources::apply(&session, &project, &recipe, Seed(19)).expect("apply resource operations");
        session.run(|access| {
            let py = access.raw_python();
            let object = py.import("bpy")?.getattr("data")?.getattr("objects")?.get_item("z-asset")?;
            let modifiers = object.getattr("modifiers")?;
            assert_eq!(modifiers.len()?, 4);
            assert_eq!(modifiers.get_item(0)?.getattr("type")?.extract::<String>()?, "TRIANGULATE");
            assert_eq!(modifiers.get_item(1)?.getattr("type")?.extract::<String>()?, "NODES");
            // Each Geometry Nodes modifier is followed by instance realization; the material
            // override comes last.
            for (index, prefix) in [(2, "SimForgeRealize_"), (3, "SimForgeSurface_")] {
                let modifier = modifiers.get_item(index)?;
                assert_eq!(modifier.getattr("type")?.extract::<String>()?, "NODES");
                let group: String = modifier.getattr("node_group")?.getattr("name")?.extract()?;
                assert!(group.starts_with(prefix), "modifier {index} uses {group}");
            }
            let core_material = py.import("bpy")?.getattr("data")?.getattr("materials")?.get_item("CoreRecipeMaterial")?;
            let core_input = modifiers.get_item(1)?.getattr("properties")?.getattr("inputs")?.getattr(geometry_material_id.as_str())?.getattr("value")?;
            assert_eq!(core_input.getattr("as_pointer")?.call0()?.extract::<usize>()?, core_material.getattr("as_pointer")?.call0()?.extract::<usize>()?, "later GN input must retain the core material identity after earlier library replacement");
            // An input-only recipe material is built like an object's material, alpha included.
            let glass_input = modifiers.get_item(1)?.getattr("properties")?.getattr("inputs")?.getattr(glass_material_id.as_str())?.getattr("value")?;
            assert_eq!(glass_input.getattr("name")?.extract::<String>()?, "SimForgeInputMaterial_glass");
            let glass_inputs = glass_input.getattr("node_tree")?.getattr("nodes")?.get_item("Principled BSDF")?.getattr("inputs")?;
            let glass_alpha = glass_inputs.get_item("Alpha")?.getattr("default_value")?.extract::<f64>()?;
            assert!((glass_alpha - 0.25).abs() < 1e-6, "input material must keep the recipe alpha, got {glass_alpha}");
            let glass_base = glass_inputs.get_item("Base Color")?.getattr("default_value")?.extract::<Vec<f64>>()?;
            assert!((glass_base[2] - 0.6).abs() < 1e-6, "input material must keep the recipe color: {glass_base:?}");
            assert_eq!(object.getattr("data")?.getattr("materials")?.len()?, 1);
            let material_nodes = object.getattr("data")?.getattr("materials")?.get_item(0)?.getattr("node_tree")?.getattr("nodes")?;
            let mut has_group = false;
            for node in material_nodes.try_iter()? {
                let node: Bound<'_, PyAny> = node?;
                if node.getattr("type")?.extract::<String>()? == "GROUP" { has_group = true; }
            }
            assert!(has_group, "shader material must contain the appended group instance");
            let material_nodes = object.getattr("data")?.getattr("materials")?.get_item(0)?.getattr("node_tree")?.getattr("nodes")?;
            let shader_instance = material_nodes.get_item("Group")?;
            let material_tree = object.getattr("data")?.getattr("materials")?.get_item(0)?.getattr("node_tree")?;
            let shader_output = shader_instance.getattr("outputs")?.try_iter()?.find_map(|socket| {
                let socket = socket.ok()?;
                (socket.getattr("identifier").ok()?.extract::<String>().ok()? == shader_output_id)
                    .then_some(socket)
            }).expect("shader instance output has stable identifier");
            let shader_output_pointer = shader_output.getattr("as_pointer")?.call0()?.extract::<usize>()?;
            let mut linked_shader_output = false;
            for link in material_tree.getattr("links")?.try_iter()? {
                let link: Bound<'_, PyAny> = link?;
                let from_socket = link.getattr("from_socket")?;
                if from_socket.getattr("as_pointer")?.call0()?.extract::<usize>()? == shader_output_pointer {
                    linked_shader_output = true;
                }
            }
            assert!(linked_shader_output, "material Surface must link from the stable shader output identifier, not a same-named float output");
            let shader_input = shader_instance.getattr("inputs")?.try_iter()?.find_map(|socket| {
                let socket = socket.ok()?;
                (socket.getattr("identifier").ok()?.extract::<String>().ok()? == shader_value_id)
                    .then_some(socket)
            }).expect("shader instance input has stable identifier");
            assert_eq!(shader_input.getattr("default_value")?.extract::<f64>()?, 0.25, "shader input must be resolved by stable identifier despite an identifier/display-name collision");
            let material_object = py.import("bpy")?.getattr("data")?.getattr("objects")?.get_item("a-material-object")?;
            assert_eq!(material_object.getattr("data")?.getattr("materials")?.len()?, 1);
            assert!(material_object.getattr("active_material")?.getattr("name")?.extract::<String>()?.starts_with("LibrarySurface"));
            let collision_object = py.import("bpy")?.getattr("data")?.getattr("objects")?.get_item("b-collision-object")?;
            assert!(collision_object.getattr("active_material")?.getattr("name")?.extract::<String>()?.starts_with("shader:SimpleSurface"), "library cache key must not collide with the SimpleSurface shader group");
            assert!(shader_instance.getattr("node_tree")?.getattr("name")?.extract::<String>()?.starts_with("SimpleSurface"), "shader cache must retain the node group, not the same-named library material");
            let depsgraph = py.import("bpy")?.getattr("context")?.call_method0("evaluated_depsgraph_get")?;
            let evaluated = object.call_method1("evaluated_get", (&depsgraph,))?;
            let mesh = evaluated.call_method0("to_mesh")?;
            let evaluated_materials = mesh.getattr("materials")?;
            let assigned_material = object.getattr("active_material")?;
            let override_group = modifiers.get_item(3)?.getattr("node_group")?;
            let material_node = override_group
                .getattr("nodes")?
                .try_iter()?
                .find_map(|node| {
                    let node = node.ok()?;
                    (node.getattr("bl_idname").ok()?.extract::<String>().ok()?
                        == "GeometryNodeSetMaterial")
                        .then_some(node)
                })
                .expect("terminal group has a Set Material node");
            let override_material = material_node.getattr("inputs")?.get_item("Material")?.getattr("default_value")?;
            assert_eq!(override_material.getattr("as_pointer")?.call0()?.extract::<usize>()?, assigned_material.getattr("as_pointer")?.call0()?.extract::<usize>()?, "terminal Set Material group must reference the assigned material");
            let material_names = evaluated_materials.try_iter()?.map(|material| {
                material?.getattr("name")?.extract::<String>()
            }).collect::<PyResult<Vec<String>>>()?;
            let assigned_name = assigned_material.getattr("name")?.extract::<String>()?;
            assert!(material_names.contains(&assigned_name), "evaluated Geometry Nodes mesh must retain its assigned shader material slot: {material_names:?}, assigned={assigned_name:?}");
            let polygons = mesh.getattr("polygons")?;
            assert!(polygons.len()? > 0, "evaluated mesh must contain faces");
            for polygon in polygons.try_iter()? {
                let polygon: Bound<'_, PyAny> = polygon?;
                let material_index = polygon.getattr("material_index")?.extract::<usize>()?;
                assert_eq!(material_names[material_index], assigned_name, "terminal surface modifier must override every evaluated face material");
            }
            let mut max_x = 0.0f64;
            for vert in mesh.getattr("vertices")?.try_iter()? {
                let vert: Bound<'_, PyAny> = vert?;
                max_x = max_x.max(vert.getattr("co")?.get_item(0)?.extract::<f64>()?);
            }
            evaluated.call_method0("to_mesh_clear")?;
            assert!(max_x > 0.9, "Geometry Nodes scale input must change evaluated geometry, got max x={max_x}");
            Ok(())
        }).expect("assert actual Blender results");
        BlendProject::empty(&session).expect("cleanup Blender document");
        Ok(())
    }).expect("initialize pinned Blender runtime");
}

/// Runs only in the pinned Blender runtime and exercises failures through `resources::apply`.
#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
#[allow(clippy::too_many_lines)] // Keep fixture creation, failures, and no-mutation checks in one Blender lifecycle.
fn live_rejects_ambiguous_inputs_and_invalid_shader_output_counts() {
    Python::initialize();
    Python::attach(|py| -> PyResult<()> {
        let session = BlenderSession::from_attached(py)
            .map_err(|e| PyErr::new::<PyRuntimeError, _>(e.to_string()))?;
        let fixture = tempfile::tempdir().expect("resource tempdir");
        let blend_path = fixture.path().join("invalid-interfaces.blend");
        let _initial_project = BlendProject::empty(&session).expect("empty project");
        session
            .run(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let groups = bpy.getattr("data")?.getattr("node_groups")?;

                let geometry = groups.call_method1("new", ("AmbiguousInputs", "GeometryNodeTree"))?;
                geometry.setattr("use_fake_user", true)?;
                let interface = geometry.getattr("interface")?;
                add_socket(py, &interface, "Geometry", "INPUT", "NodeSocketGeometry")?;
                add_socket(py, &interface, "Choice", "INPUT", "NodeSocketFloat")?;
                add_socket(py, &interface, "Choice", "INPUT", "NodeSocketFloat")?;
                add_socket(py, &interface, "Geometry", "OUTPUT", "NodeSocketGeometry")?;
                let mut choice_count = 0;
                for item in interface.getattr("items_tree")?.try_iter()? {
                    let item = item?;
                    if item.getattr("item_type")?.extract::<String>()? == "SOCKET"
                        && item.getattr("in_out")?.extract::<String>()? == "INPUT"
                        && item.getattr("name")?.extract::<String>()? == "Choice"
                    {
                        choice_count += 1;
                    }
                }
                assert_eq!(choice_count, 2, "fixture must retain duplicate input display names");

                let no_output = groups.call_method1("new", ("NoShaderOutput", "ShaderNodeTree"))?;
                no_output.setattr("use_fake_user", true)?;
                let no_output_interface = no_output.getattr("interface")?;
                add_socket(py, &no_output_interface, "Value", "INPUT", "NodeSocketFloat")?;

                let multiple_outputs = groups.call_method1("new", ("MultipleShaderOutputs", "ShaderNodeTree"))?;
                multiple_outputs.setattr("use_fake_user", true)?;
                let multiple_interface = multiple_outputs.getattr("interface")?;
                add_socket(py, &multiple_interface, "Surface A", "OUTPUT", "NodeSocketShader")?;
                add_socket(py, &multiple_interface, "Surface B", "OUTPUT", "NodeSocketShader")?;

                let kwargs = PyDict::new(py);
                kwargs.set_item("filepath", blend_path.to_string_lossy().as_ref())?;
                bpy.getattr("ops")?.getattr("wm")?.call_method("save_as_mainfile", (), Some(&kwargs))?;
                Ok(())
            })
            .expect("save deliberately invalid interface fixtures");

        let project = BlendProject::empty(&session).expect("reset scene before resource append");
        session
            .run(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let mesh = bpy.getattr("data")?.getattr("meshes")?.call_method1("new", ("EmptyResourceTarget",))?;
                let object = bpy.getattr("data")?.getattr("objects")?.call_method1("new", ("resource-target", &mesh))?;
                bpy.getattr("context")?.getattr("collection")?.getattr("objects")?.call_method1("link", (&object,))?;
                Ok(())
            })
            .expect("create resource target object");

        let digest = blake3::hash(&fs::read(&blend_path).expect("read resource fixture"))
            .to_hex()
            .to_string();
        let cases = [
            (
                "AmbiguousInputs",
                serde_json::json!({
                    "modifiers": [{
                        "kind": "geometry_nodes",
                        "resource": "lib",
                        "group": "AmbiguousInputs",
                        "inputs": {"Choice": {"kind": "float", "value": 0.5}}
                    }]
                }),
                "ambiguous node input display name \"Choice\"; use identifier",
            ),
            (
                "NoShaderOutput",
                serde_json::json!({
                    "material": {"kind": "shader_group", "resource": "lib", "group": "NoShaderOutput"}
                }),
                "shader group must expose exactly one shader output",
            ),
            (
                "MultipleShaderOutputs",
                serde_json::json!({
                    "material": {"kind": "shader_group", "resource": "lib", "group": "MultipleShaderOutputs"}
                }),
                "shader group must expose exactly one shader output",
            ),
        ];
        for (group, object_operations, expected_error) in cases {
            let mut recipe = AssetRecipe::cube("resource-target", [1.0; 3]);
            recipe.extensions.insert(
                OPERATIONS_EXTENSION.into(),
                serde_json::json!({
                    "schema_version": 2,
                    "resources": {"lib": {"path": blend_path, "blake3": digest, "dependencies": []}},
                    "objects": {"resource-target": object_operations}
                }),
            );
            let error = resources::apply(&session, &project, &recipe, Seed(1))
                .expect_err("invalid resource interface must fail preflight")
                .to_string();
            assert!(
                error.contains(expected_error),
                "{group} returned unexpected error: {error}"
            );
            session
                .run(|access| {
                    let py = access.raw_python();
                    let object = py
                        .import("bpy")?
                        .getattr("data")?
                        .getattr("objects")?
                        .get_item("resource-target")?;
                    assert_eq!(
                        object.getattr("modifiers")?.len()?,
                        0,
                        "{group} preflight failure must leave modifiers unchanged"
                    );
                    assert_eq!(
                        object.getattr("data")?.getattr("materials")?.len()?,
                        0,
                        "{group} preflight failure must leave material slots unchanged"
                    );
                    Ok(())
                })
                .expect("inspect target after rejected resource operation");
        }
        BlendProject::empty(&session).expect("cleanup Blender document");
        Ok(())
    })
    .expect("initialize pinned Blender runtime");
}

/// Runs only in the pinned Blender 5.3.0 runtime. A generator group has no Geometry input and
/// replaces the object's geometry; its integer seed receives the request seed unchanged, and a
/// named material is built once and shared by node inputs.
#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
// Keep fixture construction, application, and postconditions together as one Blender lifecycle.
#[allow(clippy::too_many_lines)]
fn live_generator_group_takes_request_seed_and_named_materials() {
    Python::initialize();
    Python::attach(|py| -> PyResult<()> {
        let session = BlenderSession::from_attached(py)
            .map_err(|e| PyErr::new::<PyRuntimeError, _>(e.to_string()))?;
        let fixture = tempfile::tempdir().expect("resource tempdir");
        let blend_path = fixture.path().join("generator.blend");
        let _initial_project = BlendProject::empty(&session).expect("empty project");
        session
            .run(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let groups = bpy.getattr("data")?.getattr("node_groups")?;
                let group = groups.call_method1("new", ("SeededGenerator", "GeometryNodeTree"))?;
                group.setattr("use_fake_user", true)?;
                let interface = group.getattr("interface")?;
                add_socket(py, &interface, "seed", "INPUT", "NodeSocketInt")?;
                add_socket(py, &interface, "panel", "INPUT", "NodeSocketMaterial")?;
                // Unconnected sockets whose stored modifier values prove the derived inputs.
                add_socket(py, &interface, "jitter", "INPUT", "NodeSocketFloat")?;
                add_socket(py, &interface, "pick", "INPUT", "NodeSocketInt")?;
                add_socket(py, &interface, "target", "INPUT", "NodeSocketObject")?;
                add_socket(py, &interface, "Geometry", "OUTPUT", "NodeSocketGeometry")?;
                let nodes = group.getattr("nodes")?;
                let links = group.getattr("links")?;
                let input = nodes.call_method1("new", ("NodeGroupInput",))?;
                let cube = nodes.call_method1("new", ("GeometryNodeMeshCube",))?;
                let set_material = nodes.call_method1("new", ("GeometryNodeSetMaterial",))?;
                let output = nodes.call_method1("new", ("NodeGroupOutput",))?;
                // The seed drives the X vertex count so the evaluated mesh proves the value.
                links.call_method1("new", (input.getattr("outputs")?.get_item("seed")?, cube.getattr("inputs")?.get_item("Vertices X")?))?;
                links.call_method1("new", (cube.getattr("outputs")?.get_item("Mesh")?, set_material.getattr("inputs")?.get_item("Geometry")?))?;
                links.call_method1("new", (input.getattr("outputs")?.get_item("panel")?, set_material.getattr("inputs")?.get_item("Material")?))?;
                links.call_method1("new", (set_material.getattr("outputs")?.get_item("Geometry")?, output.getattr("inputs")?.get_item("Geometry")?))?;

                // Instances on three points; only realized instances reach the evaluated mesh.
                let instancer = groups.call_method1("new", ("Instancer", "GeometryNodeTree"))?;
                instancer.setattr("use_fake_user", true)?;
                add_socket(py, &instancer.getattr("interface")?, "Geometry", "OUTPUT", "NodeSocketGeometry")?;
                let instancer_nodes = instancer.getattr("nodes")?;
                let instancer_links = instancer.getattr("links")?;
                let points = instancer_nodes.call_method1("new", ("GeometryNodePoints",))?;
                points.getattr("inputs")?.get_item("Count")?.setattr("default_value", 3)?;
                let instance_cube = instancer_nodes.call_method1("new", ("GeometryNodeMeshCube",))?;
                let instance_on_points = instancer_nodes.call_method1("new", ("GeometryNodeInstanceOnPoints",))?;
                let instancer_output = instancer_nodes.call_method1("new", ("NodeGroupOutput",))?;
                instancer_links.call_method1("new", (points.getattr("outputs")?.get_item("Points")?, instance_on_points.getattr("inputs")?.get_item("Points")?))?;
                instancer_links.call_method1("new", (instance_cube.getattr("outputs")?.get_item("Mesh")?, instance_on_points.getattr("inputs")?.get_item("Instance")?))?;
                instancer_links.call_method1("new", (instance_on_points.getattr("outputs")?.get_item("Instances")?, instancer_output.getattr("inputs")?.get_item("Geometry")?))?;

                let shader = groups.call_method1("new", ("PanelShader", "ShaderNodeTree"))?;
                shader.setattr("use_fake_user", true)?;
                let shader_interface = shader.getattr("interface")?;
                add_socket(py, &shader_interface, "color1", "INPUT", "NodeSocketColor")?;
                add_socket(py, &shader_interface, "Shader", "OUTPUT", "NodeSocketShader")?;
                let shader_nodes = shader.getattr("nodes")?;
                let shader_links = shader.getattr("links")?;
                let shader_input = shader_nodes.call_method1("new", ("NodeGroupInput",))?;
                let principled = shader_nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
                let shader_output = shader_nodes.call_method1("new", ("NodeGroupOutput",))?;
                shader_links.call_method1("new", (shader_input.getattr("outputs")?.get_item("color1")?, principled.getattr("inputs")?.get_item("Base Color")?))?;
                shader_links.call_method1("new", (principled.getattr("outputs")?.get_item("BSDF")?, shader_output.getattr("inputs")?.get_item("Shader")?))?;

                let gold = bpy.getattr("data")?.getattr("materials")?.call_method1("new", ("LibraryGold",))?;
                gold.setattr("use_fake_user", true)?;
                let kwargs = PyDict::new(py);
                kwargs.set_item("filepath", blend_path.to_string_lossy().as_ref())?;
                bpy.getattr("ops")?.getattr("wm")?.call_method("save_as_mainfile", (), Some(&kwargs))?;
                Ok(())
            })
            .expect("save generator fixture");

        let digest = blake3::hash(&fs::read(&blend_path).expect("read resource fixture"))
            .to_hex()
            .to_string();
        let mut objects = Vec::new();
        for name in ["generated", "plain", "instanced"] {
            objects.push(ObjectSpec::new(
                name,
                GeometrySource::Mesh {
                    mesh: Mesh::new(Vec::new(), Vec::new()),
                },
            ));
        }
        let mut recipe = AssetRecipe::new("generator-test", AssetKind::Model, "blender", objects);
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({
                "schema_version": 2,
                "resources": {"lib": {"path": blend_path, "blake3": digest, "dependencies": []}},
                "materials": {
                    "panel": {"kind": "shader_group", "resource": "lib", "group": "PanelShader",
                              "inputs": {"color1": {"kind": "color", "value": [0.1, 0.2, 0.3, 1.0]}}},
                    "gold": {"kind": "library", "resource": "lib", "material": "LibraryGold"}
                },
                "objects": {
                    "generated": {"modifiers": [{"kind": "geometry_nodes", "resource": "lib", "group": "SeededGenerator", "inputs": {
                        "seed": {"kind": "request_seed"},
                        "jitter": {"kind": "seed", "stream": "jitter"},
                        "pick": {"kind": "seed", "stream": "pick"},
                        "target": {"kind": "object", "value": "plain"},
                        "panel": {"kind": "named_material", "value": "panel"}
                    }}]},
                    "plain": {"material": {"kind": "named", "material": "gold"}},
                    "instanced": {"modifiers": [
                        {"kind": "geometry_nodes", "resource": "lib", "group": "Instancer", "inputs": {}},
                        {"kind": "triangulate"}
                    ]}
                }
            }),
        );
        resources::validate(&recipe).expect("valid generator recipe");

        let reset_scene = || {
            let project = BlendProject::empty(&session).expect("reset scene");
            session
                .run(|access| {
                    let py = access.raw_python();
                    let bpy = py.import("bpy")?;
                    for name in ["generated", "plain", "instanced"] {
                        let mesh = bpy.getattr("data")?.getattr("meshes")?.call_method1("new", (name,))?;
                        let object = bpy.getattr("data")?.getattr("objects")?.call_method1("new", (name, &mesh))?;
                        bpy.getattr("context")?.getattr("collection")?.getattr("objects")?.call_method1("link", (&object,))?;
                    }
                    Ok(())
                })
                .expect("create empty recipe objects");
            project
        };

        let project = reset_scene();
        let error = resources::apply(&session, &project, &recipe, Seed(1 << 31))
            .expect_err("request seed above i32::MAX must fail")
            .to_string();
        assert!(error.contains("2147483647") || error.contains("2^31"), "unexpected seed range error: {error}");

        let project = reset_scene();
        resources::apply(&session, &project, &recipe, Seed(5)).expect("apply generator operations");
        session.run(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let object = bpy.getattr("data")?.getattr("objects")?.get_item("generated")?;
            let depsgraph = bpy.getattr("context")?.call_method0("evaluated_depsgraph_get")?;
            let evaluated = object.call_method1("evaluated_get", (&depsgraph,))?;
            let mesh = evaluated.call_method0("to_mesh")?;
            // A 5x2x2 cube grid has 5*2*2 - 3*0*0 = 20 surface vertices.
            assert_eq!(mesh.getattr("vertices")?.len()?, 20, "request seed 5 must reach the integer socket unchanged");
            // Blender can leave an empty, unused slot beside the one Set Material adds, so check
            // the materials that faces actually reference.
            let materials = mesh.getattr("materials")?;
            let mut names = Vec::new();
            for polygon in mesh.getattr("polygons")?.try_iter()? {
                let material = materials.get_item(polygon?.getattr("material_index")?)?;
                let name = if material.is_none() { "<none>".to_owned() } else { material.getattr("name")?.extract::<String>()? };
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            assert_eq!(names, ["panel"], "named material keeps its key as the material name");
            let panel = bpy.getattr("data")?.getattr("materials")?.get_item("panel")?;
            let group_node = panel.getattr("node_tree")?.getattr("nodes")?.try_iter()?.find_map(|node| {
                let node = node.ok()?;
                (node.getattr("type").ok()?.extract::<String>().ok()? == "GROUP").then_some(node)
            }).expect("named shader material instantiates its group");
            let color = group_node.getattr("inputs")?.get_item("color1")?.getattr("default_value")?.extract::<Vec<f64>>()?;
            assert!((color[2] - 0.3).abs() < 1e-6, "named shader input must be set: {color:?}");
            evaluated.call_method0("to_mesh_clear")?;
            let modifier = object.getattr("modifiers")?.get_item(0)?;
            let stored = |name: &str| -> PyResult<Bound<'_, PyAny>> {
                let items = modifier.getattr("node_group")?.getattr("interface")?.getattr("items_tree")?;
                let identifier = items.get_item(name)?.getattr("identifier")?.extract::<String>()?;
                modifier.getattr("properties")?.getattr("inputs")?.getattr(identifier.as_str())?.getattr("value")
            };
            let jitter = stored("jitter")?.extract::<f64>()?;
            let expected_jitter = Seed(5).derive("jitter", 0).unit_f64("blender:operations", 0);
            assert!(
                (0.0..1.0).contains(&expected_jitter) && (jitter - expected_jitter).abs() < 1e-6,
                "a float seed socket takes the stream's unit value {expected_jitter}, stored {jitter}"
            );
            assert_eq!(
                stored("pick")?.extract::<u64>()?,
                Seed(5).derive("pick", 0).0 >> 33,
                "an integer seed socket takes the top 31 bits of the stream"
            );
            assert_eq!(
                stored("target")?.getattr("name")?.extract::<String>()?,
                "plain",
                "an object input resolves the named scene object"
            );
            // Three realized 8-vertex cubes, triangulated by the modifier after the realization.
            let instanced = bpy.getattr("data")?.getattr("objects")?.get_item("instanced")?;
            let instanced = instanced.call_method1("evaluated_get", (&depsgraph,))?;
            let instanced_mesh = instanced.call_method0("to_mesh")?;
            assert_eq!(instanced_mesh.getattr("vertices")?.len()?, 24, "instances must be realized");
            assert_eq!(instanced_mesh.getattr("polygons")?.len()?, 36, "realized cubes must reach later modifiers");
            instanced.call_method0("to_mesh_clear")?;
            let plain = bpy.getattr("data")?.getattr("objects")?.get_item("plain")?;
            let slot_names = |collection: Bound<'_, PyAny>, field: Option<&str>| -> PyResult<Vec<String>> {
                collection.try_iter()?.map(|item| {
                    let item = item?;
                    let material = match field { Some(field) => item.getattr(field)?, None => item };
                    if material.is_none() { Ok("<none>".to_owned()) } else { material.getattr("name")?.extract() }
                }).collect()
            };
            let object_slots = slot_names(plain.getattr("material_slots")?, Some("material"))?;
            let data_slots = slot_names(plain.getattr("data")?.getattr("materials")?, None)?;
            assert!(
                object_slots.len() == 1 && object_slots[0].starts_with("LibraryGold"),
                "named library material must fill the plain object's only slot: object {object_slots:?}, data {data_slots:?}"
            );
            Ok(())
        }).expect("inspect generated object");
        drop(project);
        Ok(())
    })
    .expect("live generator test");
}

#[cfg(unix)]
#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_generation_rejects_an_image_the_gltf_exporter_would_misread() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let fixture = tempfile::tempdir().expect("resource tempdir");
    let root = fs::canonicalize(fixture.path()).expect("canonical fixture directory");
    let resource = root.join("textured.blend");
    let texture = root.join("texture.png");
    let decoy = root.join("sub/texture.png");
    // Blender resolves `..` by name and reads `texture.png`. Its glTF exporter opens the path
    // after the symlink, where `..` leads to the directory `sub`.
    fs::create_dir_all(root.join("sub/deep")).expect("create directories");
    unix_fs::symlink("sub/deep", root.join("link")).expect("create directory symlink");
    for path in [&texture, &decoy] {
        fs::write(path, b"not read as an image").expect("write texture");
    }
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to author the resource")
        .run(|access| {
            let py = access.raw_python();
            let globals = PyDict::new(py);
            globals.set_item("resource", resource.to_string_lossy().as_ref())?;
            globals.set_item("texture", texture.to_string_lossy().as_ref())?;
            globals.set_item(
                "detour",
                root.join("link/../texture.png").to_string_lossy().as_ref(),
            )?;
            py.import("builtins")?.call_method1(
                "exec",
                (
                    concat!(
                        "import bpy\n",
                        "image = bpy.data.images.load(texture)\n",
                        "image.filepath_raw = detour\n",
                        "material = bpy.data.materials.new('Textured')\n",
                        "material.use_nodes = True\n",
                        "material.node_tree.nodes.new('ShaderNodeTexImage').image = image\n",
                        "bpy.data.libraries.write(resource, {material}, fake_user=True)\n",
                        "bpy.data.materials.remove(material)\n",
                        "bpy.data.images.remove(image)\n",
                    ),
                    globals,
                ),
            )?;
            Ok(())
        })
        .expect("author a material that reads an image");
    let digest = blake3::hash(&fs::read(&resource).expect("read resource"))
        .to_hex()
        .to_string();
    let mut recipe = AssetRecipe::cube("textured", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 2,
        "resources": {"lib": {"path": resource, "blake3": digest, "dependencies": [texture]}},
        "objects": {"textured": {"material": {"kind": "library", "resource": "lib", "material": "Textured"}}}
    }));
    let inputs = generator
        .input_files(&recipe)
        .expect("discover the resource and the image that Blender reads");
    assert!(
        inputs.contains(&texture) && !inputs.contains(&decoy),
        "inputs: {inputs:?}"
    );

    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let generate = |format: OutputFormat| {
        let output = tempfile::tempdir().expect("temporary output directory");
        let formats = [format];
        let request = GenerationRequest::new(
            &recipe,
            output.path(),
            &formats,
            Seed(0),
            &limits,
            &cancellation,
        );
        generator.generate(&request).map(|_| ())
    };
    // The PLY writer reads no image.
    generate(OutputFormat::Ply).expect("generate a format that reads no image file");
    for format in [OutputFormat::Glb, OutputFormat::Gltf, OutputFormat::Sdf] {
        let error = generate(format)
            .expect_err("the exporter would read a file that is no input")
            .to_string();
        assert!(
            error.contains("glTF exporter would read image")
                && error.contains(decoy.to_string_lossy().as_ref()),
            "{format}: {error}"
        );
    }
}

#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_generation_rejects_oversized_request_seed_before_scene_mutation() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let fixture = tempfile::tempdir().expect("resource tempdir");
    // Generation must stop before Blender loads the resource, so any bytes with a matching
    // digest serve as the resource file.
    let resource = fixture.path().join("unused.blend");
    fs::write(&resource, b"never loaded").expect("write resource");
    let digest = blake3::hash(&fs::read(&resource).expect("read resource"))
        .to_hex()
        .to_string();
    let mut recipe = AssetRecipe::cube("seeded", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 2,
        "resources": {"lib": {"path": resource, "blake3": digest, "dependencies": []}},
        "objects": {"seeded": {"modifiers": [{"kind": "geometry_nodes", "resource": "lib", "group": "G", "inputs": {
            "Seed": {"kind": "request_seed"}
        }}]}}
    }));
    let object_names = || -> Vec<String> {
        Python::attach(BlenderSession::from_attached)
            .expect("attach Blender to inspect the scene")
            .run(|access| {
                access
                    .raw_python()
                    .import("bpy")?
                    .getattr("data")?
                    .getattr("objects")?
                    .try_iter()?
                    .map(|object| object?.getattr("name")?.extract::<String>())
                    .collect::<PyResult<Vec<_>>>()
                    .map_err(Into::into)
            })
            .expect("list scene objects")
    };
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to mark the scene")
        .run(|access| {
            let bpy = access.raw_python().import("bpy")?;
            let mesh = bpy
                .getattr("data")?
                .getattr("meshes")?
                .call_method1("new", ("SeedMarker",))?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .call_method1("new", ("SeedMarker", mesh))?;
            bpy.getattr("context")?
                .getattr("collection")?
                .getattr("objects")?
                .call_method1("link", (&object,))?;
            Ok(())
        })
        .expect("add scene marker");
    let before = object_names();
    assert!(before.iter().any(|name| name == "SeedMarker"));

    let output = tempfile::tempdir().expect("temporary output directory");
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let formats = [OutputFormat::Glb];
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(1 << 31),
        &limits,
        &cancellation,
    );
    let error = generator
        .generate(&request)
        .expect_err("request seed above i32::MAX must fail")
        .to_string();
    assert!(
        error.contains("2147483647"),
        "unexpected seed range error: {error}"
    );
    // A failure after preflight would have reset the document and built the recipe object.
    assert_eq!(
        object_names(),
        before,
        "seed rejection must precede scene mutation"
    );
}

#[test]
#[ignore = "requires pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_decimate_modifiers_reduce_a_grid_as_configured() {
    use simforge_graph::{Graph, Operation};
    use std::collections::BTreeMap;

    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let triangles = |modifiers: serde_json::Value| -> (usize, usize) {
        let mut recipe = AssetRecipe::cube("plate", [1.0; 3]);
        recipe.generator = "blender".into();
        recipe.objects[0].geometry = GeometrySource::Graph {
            graph: Graph::new(
                BTreeMap::from([(
                    "grid".to_owned(),
                    Operation::Grid {
                        size: [4.0, 4.0],
                        subdivisions: [4, 4],
                    },
                )]),
                "grid",
            ),
        };
        recipe.extensions.insert(
            OPERATIONS_EXTENSION.into(),
            serde_json::json!({
                "schema_version": 2,
                "objects": {"plate": {"modifiers": modifiers}}
            }),
        );
        let output = tempfile::tempdir().expect("temporary output directory");
        let limits = GenerationLimits::default();
        let cancellation = CancellationToken::new();
        let formats = [OutputFormat::Glb];
        let request = GenerationRequest::new(
            &recipe,
            output.path(),
            &formats,
            Seed(3),
            &limits,
            &cancellation,
        );
        let metrics = generator
            .generate(&request)
            .expect("generate decimated grid")
            .metrics;
        (metrics.vertices, metrics.triangles)
    };

    assert_eq!(
        triangles(serde_json::json!([])),
        (25, 32),
        "a 4 by 4 grid has 25 vertices and 32 triangles"
    );
    assert_eq!(
        triangles(serde_json::json!([{"kind": "decimate_planar", "angle_limit": 0.1}])),
        (4, 2),
        "a planar dissolve leaves one quad of a flat grid"
    );
    assert_eq!(
        triangles(serde_json::json!([{"kind": "decimate_unsubdivide", "iterations": 2}])),
        (14, 14),
        "two unsubdivide iterations in Blender 5.3.0, whose odd passes leave a diagonal lattice"
    );
    let (_, collapsed) =
        triangles(serde_json::json!([{"kind": "decimate_collapse", "ratio": 0.5}]));
    assert!(
        (14..=18).contains(&collapsed),
        "collapse at ratio 0.5 keeps about half of 32 triangles, got {collapsed}"
    );
}

fn add_socket(
    py: Python<'_>,
    interface: &Bound<'_, PyAny>,
    name: &str,
    direction: &str,
    socket_type: &str,
) -> PyResult<String> {
    let kwargs = PyDict::new(py);
    kwargs.set_item("in_out", direction)?;
    kwargs.set_item("socket_type", socket_type)?;
    let socket = interface.call_method("new_socket", (name,), Some(&kwargs))?;
    socket.getattr("identifier")?.extract()
}

#[test]
#[ignore = "requires the pinned Blender 5.3.0 and CPython 3.13 runtime"]
fn live_usd_export_rejects_an_image_named_as_a_path() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let fixture = tempfile::tempdir().expect("resource tempdir");
    let root = fs::canonicalize(fixture.path()).expect("canonical fixture directory");
    let resource = root.join("named.blend");
    // Blender's USD exporter names the file of an image that has no stored path after the
    // datablock, and writes the bytes packed into it.
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to author the resource")
        .run(|access| {
            let py = access.raw_python();
            let globals = PyDict::new(py);
            globals.set_item("resource", resource.to_string_lossy().as_ref())?;
            py.import("builtins")?.call_method1(
                "exec",
                (
                    concat!(
                        "import bpy\n",
                        "image = bpy.data.images.new('../../escaped', 4, 4)\n",
                        "image.pack(data=b'not an image', data_len=12)\n",
                        "assert [file.filepath for file in image.packed_files] == ['']\n",
                        "material = bpy.data.materials.new('Named')\n",
                        "material.use_nodes = True\n",
                        "tree = material.node_tree\n",
                        "texture = tree.nodes.new('ShaderNodeTexImage')\n",
                        "texture.image = image\n",
                        // The exporter writes the image of a texture that a shader uses.
                        "shader = tree.nodes['Principled BSDF']\n",
                        "tree.links.new(texture.outputs['Color'], shader.inputs['Base Color'])\n",
                        "assert shader.inputs['Base Color'].is_linked\n",
                        "bpy.data.libraries.write(resource, {material}, fake_user=True)\n",
                        "bpy.data.materials.remove(material)\n",
                        "bpy.data.images.remove(image)\n",
                    ),
                    globals,
                ),
            )?;
            Ok(())
        })
        .expect("author a material with a packed image that has no path");
    let digest = blake3::hash(&fs::read(&resource).expect("read resource"))
        .to_hex()
        .to_string();
    let mut recipe = AssetRecipe::cube("named", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 2,
        "resources": {"lib": {"path": resource, "blake3": digest, "dependencies": []}},
        "objects": {"named": {"material": {"kind": "library", "resource": "lib", "material": "Named"}}}
    }));
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let generate = |format: OutputFormat, name: &str| {
        // The exporter would write two directories above its textures directory.
        let output = root.join(name).join("output");
        fs::create_dir_all(&output).expect("create the output directory");
        let formats = [format];
        let request =
            GenerationRequest::new(&recipe, &output, &formats, Seed(0), &limits, &cancellation);
        generator.generate(&request).map(|_| ())
    };
    generate(OutputFormat::Ply, "ply").expect("generate a format that writes no image");
    for format in [
        OutputFormat::Usd,
        OutputFormat::Usda,
        OutputFormat::Usdc,
        OutputFormat::Usdz,
    ] {
        let name = format.to_string();
        let error = generate(format, &name)
            .expect_err("the exporter would write outside the output directory")
            .to_string();
        assert!(
            error.contains("USD exporter would name a file after image")
                && error.contains("../../escaped"),
            "{format}: {error}"
        );
        for escaped in ["escaped", "escaped.png"] {
            assert!(
                !root.join(&name).join(escaped).exists() && !root.join(escaped).exists(),
                "{format} wrote {escaped}"
            );
        }
    }
}
