use std::{collections::BTreeMap, fs};

use blr::{
    BlendProject, BlenderSession,
    pyo3::{
        self,
        prelude::*,
        types::{PyAnyMethods, PyDict},
    },
};
use simforge_blender::resources::{self, OPERATIONS_EXTENSION};
use simforge_core::{AssetKind, AssetRecipe, GeometrySource, ObjectSpec, Seed, Transform};

#[test]
fn resource_extension_rejects_unknown_resource_references() {
    let mut recipe = AssetRecipe::cube("object", [1.0; 3]);
    recipe.extensions.insert(OPERATIONS_EXTENSION.into(), serde_json::json!({
        "schema_version": 1,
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
        "schema_version": 1,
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

/// Runs only in the pinned Blender 5.2.2 runtime. The fixture and its consumer share one process;
/// only datablocks are serialized in the `.blend` resource.
#[test]
#[ignore = "requires pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep fixture construction, application, and postconditions together as one Blender lifecycle.
#[allow(clippy::too_many_lines)]
fn live_appends_parameterized_group_applies_ordered_modifiers_and_shader_material() {
    Python::initialize();
    Python::attach(|py| -> PyResult<()> {
        let session = BlenderSession::from_attached(py).map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let fixture = tempfile::tempdir().expect("fixture tempdir");
        let blend_path = fixture.path().join("resources.blend");
        let dependency_path = fixture.path().join("texture.data");
        fs::write(&dependency_path, b"declared external dependency").expect("write dependency");
        let project = BlendProject::empty(&session).expect("empty project");
        let (scale_id, geometry_material_id, shader_value_id, shader_output_id) = session.with_python(|access| {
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
            Ok((scale_id, geometry_material_id, shader_value_id, shader_output_id))
        }).expect("build and save self-contained resource");

        // Re-open a clean scene, add the recipe object, then apply resources to that object.
        let project = BlendProject::empty(&session).expect("reset scene");
        session.with_python(|access| {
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
        let mut recipe = AssetRecipe {
            schema_version: AssetRecipe::SCHEMA_VERSION,
            name: "resource-test".into(), kind: AssetKind::Model, generator: "blender".into(),
            objects: vec![
                ObjectSpec { name: "a-material-object".into(), geometry: GeometrySource::Mesh { mesh: simforge_core::Mesh { positions: vec![], triangles: vec![], normals: vec![], uvs: vec![] } }, transform: Transform::default(), material: Some("core".into()) },
                ObjectSpec { name: "b-collision-object".into(), geometry: GeometrySource::Mesh { mesh: simforge_core::Mesh { positions: vec![], triangles: vec![], normals: vec![], uvs: vec![] } }, transform: Transform::default(), material: Some("core".into()) },
                ObjectSpec { name: "z-asset".into(), geometry: GeometrySource::Mesh { mesh: simforge_core::Mesh { positions: vec![], triangles: vec![], normals: vec![], uvs: vec![] } }, transform: Transform::default(), material: Some("core".into()) },
            ],
            materials: BTreeMap::from([("core".into(), simforge_core::Material::default())]), metadata: BTreeMap::new(), extensions: BTreeMap::new(),
        };
        let mut operations = serde_json::json!({
            "schema_version":1,
            "resources":{"lib":{"path":blend_path,"blake3":digest,"dependencies":[dependency_path]}},
            "objects":{"z-asset":{
                "modifiers":[{"kind":"triangulate"},{"kind":"geometry_nodes","resource":"lib","group":"ScaleGeometry","inputs":{}}],
                "material":{"kind":"shader_group","resource":"lib","group":"SimpleSurface","inputs":{}}
            },"a-material-object":{"material":{"kind":"library","resource":"lib","material":"LibrarySurface"}},"b-collision-object":{"material":{"kind":"library","resource":"lib","material":"shader:SimpleSurface"}}}
        });
        operations["objects"]["z-asset"]["modifiers"][1]["inputs"][scale_id.clone()] = serde_json::json!({"kind":"vector","value":[2.0,2.0,2.0]});
        operations["objects"]["z-asset"]["modifiers"][1]["inputs"][geometry_material_id.clone()] = serde_json::json!({"kind":"material","value":"core"});
        operations["objects"]["z-asset"]["material"]["inputs"][shader_value_id.clone()] = serde_json::json!({"kind":"float","value":0.25});
        recipe.extensions.insert(OPERATIONS_EXTENSION.into(), operations);
        resources::validate(&recipe).expect("valid resource digest and extension");
        assert!(resources::input_files(&recipe).expect("declared input closure").contains(&dependency_path));
        let mut bad_digest = recipe.clone();
        bad_digest.extensions.get_mut(OPERATIONS_EXTENSION).expect("operations extension exists")["resources"]["lib"]["blake3"] = serde_json::json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert!(resources::validate(&bad_digest).expect_err("mutated digest must be rejected").to_string().contains("digest mismatch"));
        resources::apply(&session, &project, &recipe, Seed(19)).expect("apply resource operations");
        session.with_python(|access| {
            let py = access.raw_python();
            let object = py.import("bpy")?.getattr("data")?.getattr("objects")?.get_item("z-asset")?;
            let modifiers = object.getattr("modifiers")?;
            assert_eq!(modifiers.len()?, 3);
            assert_eq!(modifiers.get_item(0)?.getattr("type")?.extract::<String>()?, "TRIANGULATE");
            assert_eq!(modifiers.get_item(1)?.getattr("type")?.extract::<String>()?, "NODES");
            assert_eq!(modifiers.get_item(2)?.getattr("type")?.extract::<String>()?, "NODES");
            let core_material = py.import("bpy")?.getattr("data")?.getattr("materials")?.get_item("CoreRecipeMaterial")?;
            let core_input = modifiers.get_item(1)?.getattr("properties")?.getattr("inputs")?.getattr(geometry_material_id.as_str())?.getattr("value")?;
            assert_eq!(core_input.getattr("as_pointer")?.call0()?.extract::<usize>()?, core_material.getattr("as_pointer")?.call0()?.extract::<usize>()?, "later GN input must retain the core material identity after earlier library replacement");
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
            let override_group = modifiers.get_item(2)?.getattr("node_group")?;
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
#[ignore = "requires pinned Blender 5.2.2 and CPython 3.13 runtime"]
#[allow(clippy::too_many_lines)] // Keep fixture creation, failures, and no-mutation checks in one Blender lifecycle.
fn live_rejects_ambiguous_inputs_and_invalid_shader_output_counts() {
    Python::initialize();
    Python::attach(|py| -> PyResult<()> {
        let session = BlenderSession::from_attached(py)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let fixture = tempfile::tempdir().expect("resource tempdir");
        let blend_path = fixture.path().join("invalid-interfaces.blend");
        let _initial_project = BlendProject::empty(&session).expect("empty project");
        session
            .with_python(|access| {
                let py = access.raw_python();
                let bpy = py.import("bpy")?;
                let groups = bpy.getattr("data")?.getattr("node_groups")?;

                let geometry = groups.call_method1("new", ("AmbiguousInputs", "GeometryNodeTree"))?;
                geometry.setattr("use_fake_user", true)?;
                let interface = geometry.getattr("interface")?;
                add_socket(py, &interface, "Geometry", "INPUT", "NodeSocketGeometry")?;
                add_socket(py, &interface, "Choice", "INPUT", "NodeSocketFloat")?;
                add_socket(py, &interface, "Choice", "INPUT", "NodeSocketFloat")?;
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
            .with_python(|access| {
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
                    "schema_version": 1,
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
                .with_python(|access| {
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
