//! Live check that discovery and generation keep Blender's script auto-execution disabled
//! (ignored outside the pinned runtime).

use std::collections::BTreeMap;
use std::fs;

use blr::BlenderSession;
use blr::pyo3::prelude::*;
use blr::pyo3::types::PyDict;
use simforge_blender::BlenderGenerator;
use simforge_blender::resources::{
    BlendResource, BlenderOperations, MaterialSource, ModifierSpec, ObjectOperations,
};
use simforge_core::{
    AssetRecipe, CancellationToken, GenerationLimits, GenerationRequest, Generator, OutputFormat,
    Seed,
};

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_operations_discovery_and_generation_disable_script_auto_execute() {
    let generator = BlenderGenerator::try_new().expect("initialize Blender runtime");
    let dir = tempfile::tempdir().expect("temporary fixture directory");
    let resource_path = dir.path().join("driver_group.blend");
    let marker = dir.path().join("auto-executed");

    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to author resource")
        .with_python(|access| {
            let py = access.raw_python();
            let globals = PyDict::new(py);
            globals.set_item("resource_path", resource_path.to_string_lossy().as_ref())?;
            globals.set_item("marker", marker.to_string_lossy().as_ref())?;
            let filepaths = py
                .import("bpy")?
                .getattr("context")?
                .getattr("preferences")?
                .getattr("filepaths")?;
            filepaths.setattr("use_scripts_auto_execute", true)?;
            py.import("builtins")?.call_method1(
                "exec",
                (
                    concat!(
                        "import bpy\n",
                        "tree = bpy.data.node_groups.new('AutoExecGroup', 'GeometryNodeTree')\n",
                        "tree.use_fake_user = True\n",
                        "tree.interface.new_socket(name='Geometry', in_out='INPUT', socket_type='NodeSocketGeometry')\n",
                        "tree.interface.new_socket(name='Geometry', in_out='OUTPUT', socket_type='NodeSocketGeometry')\n",
                        "nodes = tree.nodes\n",
                        "group_in = nodes.new('NodeGroupInput')\n",
                        "group_out = nodes.new('NodeGroupOutput')\n",
                        "transform = nodes.new('GeometryNodeTransform')\n",
                        "tree.links.new(group_in.outputs['Geometry'], transform.inputs['Geometry'])\n",
                        "tree.links.new(transform.outputs['Geometry'], group_out.inputs['Geometry'])\n",
                        "translation = transform.inputs['Translation']\n",
                        "driver = tree.driver_add(translation.path_from_id('default_value'), 0).driver\n",
                        "driver.expression = \"__import__('builtins').open(\" + repr(marker) + \", 'w').write('executed') or 0.25\"\n",
                        // Positive control: with auto-execution enabled, evaluating the
                        // group in this process runs the driver, so the final absence
                        // check cannot pass merely because the driver never evaluates.
                        "import os\n",
                        "bpy.ops.mesh.primitive_cube_add()\n",
                        "probe = bpy.context.object\n",
                        "probe.modifiers.new('probe', 'NODES').node_group = tree\n",
                        "bpy.context.view_layer.update()\n",
                        "probe.evaluated_get(bpy.context.evaluated_depsgraph_get())\n",
                        "assert os.path.exists(marker), 'control: driver did not run with auto-execution enabled'\n",
                        "os.remove(marker)\n",
                        "bpy.data.objects.remove(probe)\n",
                        "bpy.ops.wm.save_as_mainfile(filepath=resource_path)\n",
                    ),
                    globals,
                ),
            )?;
            Ok(())
        })
        .expect("author driver-bearing Geometry Nodes resource");

    let resource_bytes = fs::read(&resource_path).expect("read resource for digest");
    let resource = BlendResource::new(
        &resource_path,
        blake3::hash(&resource_bytes).to_hex().to_string(),
    );
    let operations = BlenderOperations::new(
        BTreeMap::from([("driver".into(), resource)]),
        BTreeMap::from([(
            "auto-execute-resource".into(),
            ObjectOperations {
                modifiers: vec![ModifierSpec::GeometryNodes {
                    resource: "driver".into(),
                    group: "AutoExecGroup".into(),
                    inputs: BTreeMap::new(),
                }],
                material: None::<MaterialSource>,
            },
        )]),
    );
    let mut recipe = AssetRecipe::cube("auto-execute-resource", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.extensions.insert(
        "blender:operations".into(),
        serde_json::to_value(operations).expect("serialize Blender operations"),
    );

    let inputs = generator
        .input_files(&recipe)
        .expect("discover Blender resource dependencies");
    assert!(inputs.contains(&resource_path));
    assert_auto_execute_is_disabled();

    let output = tempfile::tempdir().expect("temporary output directory");
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &[OutputFormat::Glb],
        Seed(0),
        &limits,
        &cancellation,
    );
    generator
        .generate(&request)
        .expect("generate with auto-execution disabled");
    assert_auto_execute_is_disabled();
    assert!(!marker.exists(), "appended node-group driver executed");
}

fn assert_auto_execute_is_disabled() {
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender to inspect preferences")
        .with_python(|access| {
            let enabled = access
                .raw_python()
                .import("bpy")?
                .getattr("context")?
                .getattr("preferences")?
                .getattr("filepaths")?
                .getattr("use_scripts_auto_execute")?
                .extract::<bool>()?;
            assert!(!enabled, "script auto-execution preference stayed enabled");
            Ok(())
        })
        .expect("read script auto-execution preference");
}
