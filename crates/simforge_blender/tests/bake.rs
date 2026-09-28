use simforge_blender::bake;
use simforge_blender::bake::{BAKE_EXTENSION, BakeMap};
use simforge_core::AssetRecipe;
use simforge_core::CancellationToken;
use simforge_core::GenerationLimits;
use simforge_core::GenerationRequest;
use simforge_core::Generator;
use simforge_core::Material;
use simforge_core::OutputFormat;
use simforge_core::Seed;

#[test]
fn bake_extension_is_strict_and_validated() {
    let mut recipe = AssetRecipe::cube("bake", [1.0; 3]);
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor","Normal"]}),
    );
    let spec = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    assert_eq!(spec.maps, [BakeMap::BaseColor, BakeMap::Normal]);

    for invalid in [
        serde_json::json!({"schema_version":2,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"]}),
        serde_json::json!({"schema_version":1,"resolution":15,"samples":1,"margin":0,"maps":["BaseColor"]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":0,"margin":0,"maps":["BaseColor"]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":8,"maps":["BaseColor"]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":[]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor","BaseColor"]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["Metallic"]}),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"],"unknown":true}),
    ] {
        recipe.extensions.insert(BAKE_EXTENSION.into(), invalid);
        assert!(bake::parse_bake(&recipe).is_err());
    }
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep generation, pixel checks, and reimport checks in one live bake lifecycle.
#[allow(clippy::too_many_lines)]
fn live_bake_writes_pixels_and_baked_glb_material() {
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDictMethods};
    use blr::types::{Image, ImageExt};

    let generator = simforge_blender::BlenderGenerator::try_new().expect("initialize Blender");
    let mut recipe = AssetRecipe::cube("bake-fixture", [1.0; 3]);
    recipe.generator = "blender".into();
    recipe.materials.insert(
        "red".into(),
        Material {
            base_color: [0.9, 0.1, 0.05, 1.0],
            metallic: 0.3,
            roughness: 0.35,
        },
    );
    recipe.objects[0].material = Some("red".into());
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor","Roughness","Normal"]}),
    );
    let output = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output.path(),
        &formats,
        Seed(11),
        &limits,
        &cancellation,
    );
    let generated = generator.generate(&request).expect("bake and export");
    assert_eq!(
        generated
            .metadata
            .get("blender_bake_engine")
            .expect("bake reports its engine"),
        "cycles_cpu"
    );
    for map in ["base_color", "roughness", "normal"] {
        let image_path = output
            .path()
            .join(format!("textures/object_0000_{map}.png"));
        let png = std::fs::read(&image_path).expect("read baked PNG");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(
            u32::from_be_bytes(
                png[16..20]
                    .try_into()
                    .expect("PNG width field has four bytes")
            ),
            16
        );
        assert_eq!(
            u32::from_be_bytes(
                png[20..24]
                    .try_into()
                    .expect("PNG height field has four bytes")
            ),
            16
        );
    }
    if let Some(results_dir) = std::env::var_os("SIMFORGE_LIVE_OUTPUT") {
        let results_dir = std::path::PathBuf::from(results_dir);
        std::fs::create_dir_all(&results_dir).expect("create live results directory");
        std::fs::copy(
            output.path().join("textures/object_0000_base_color.png"),
            results_dir.join("bake-base-color.png"),
        )
        .expect("retain base-color bake result");
    }
    Python::attach(BlenderSession::from_attached)
        .expect("attach Blender for pixel inspection")
        .with_python(|access| {
            let image = Image::load(
                access,
                output.path().join("textures/object_0000_base_color.png"),
            )?;
            let pixels = image.read_pixels(access)?;
            assert_eq!(pixels.len(), 16 * 16 * 4);
            assert!(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[0] > 0.75 && pixel[1] < 0.25 && pixel[2] < 0.2),
                "expected baked red diffuse pixels, observed no matching pixel"
            );
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let existing_objects = bpy.getattr("data")?.getattr("objects")?;
            let existing_count = existing_objects.len()?;
            bpy.getattr("ops")?
                .getattr("import_scene")?
                .getattr("gltf")?
                .call(
                    (),
                    Some(&{
                        let kwargs = blr::pyo3::types::PyDict::new(py);
                        kwargs.set_item(
                            "filepath",
                            output
                                .path()
                                .join("bake-fixture.glb")
                                .to_string_lossy()
                                .as_ref(),
                        )?;
                        kwargs
                    }),
                )?;
            let imported = bpy.getattr("data")?.getattr("objects")?;
            let mut imported_baked_material = false;
            for (index, object) in imported.try_iter()?.enumerate() {
                if index < existing_count {
                    continue;
                }
                let object = object?;
                if object.getattr("type")?.extract::<String>()? != "MESH" {
                    continue;
                }
                for material in object.getattr("data")?.getattr("materials")?.try_iter()? {
                    let material = material?;
                    if material.is_none() || !material.getattr("use_nodes")?.extract::<bool>()? {
                        continue;
                    }
                    for node in material
                        .getattr("node_tree")?
                        .getattr("nodes")?
                        .try_iter()?
                    {
                        let node = node?;
                        if node.getattr("type")?.extract::<String>()? == "TEX_IMAGE"
                            && !node.getattr("image")?.is_none()
                        {
                            imported_baked_material = true;
                        }
                    }
                }
            }
            assert!(
                imported_baked_material,
                "reimported GLB must retain baked image material references"
            );
            Ok(())
        })
        .expect("inspect baked pixels");
    let glb = std::fs::read(output.path().join("bake-fixture.glb")).expect("read GLB");
    assert!(
        glb.windows(5).any(|bytes| bytes == b"image"),
        "GLB must include baked image/material references"
    );
    assert!(generated.artifacts.iter().any(
        |artifact| artifact.path == std::path::Path::new("textures/object_0000_base_color.png")
    ));
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
fn live_bake_error_restores_metallic_and_removes_temporary_nodes() {
    use blr::BlendProject;
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let _project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "bake-error-fixture")?;
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("BakeErrorMaterial",))?;
            material.setattr("use_nodes", true)?;
            let metallic = material
                .getattr("node_tree")?
                .getattr("nodes")?
                .get_item("Principled BSDF")?
                .getattr("inputs")?
                .get_item("Metallic")?;
            metallic.setattr("default_value", 0.7)?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&material,))?;
            // `bpy.ops.object` is rebuilt on every access, so shadow it with a
            // module attribute that delegates everything except `bake`.
            let namespace = PyDict::new(py);
            namespace.set_item("bpy", &bpy)?;
            py.run(
                c"class _FailingObjectOps:\n    def __init__(self, real):\n        self._real = real\n    def __getattr__(self, name):\n        return getattr(self._real, name)\n    def bake(self, **kwargs):\n        raise RuntimeError('injected bake failure')\nbpy.ops.object = _FailingObjectOps(bpy.ops.object)\n",
                Some(&namespace),
                Some(&namespace),
            )?;

            let mut recipe = AssetRecipe::cube("bake-error-fixture", [1.0; 3]);
            recipe.objects[0].name = "bake-error-fixture".into();
            recipe.extensions.insert(
                BAKE_EXTENSION.into(),
                serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"]}),
            );
            let output = tempfile::tempdir().expect("temporary output");
            let formats = [OutputFormat::Glb];
            let limits = GenerationLimits::default();
            let cancellation = CancellationToken::new();
            let request = GenerationRequest::new(
                &recipe,
                output.path(),
                &formats,
                Seed(43),
                &limits,
                &cancellation,
            );
            let spec = bake::parse_bake(&recipe)
                .expect("valid bake extension parses")
                .expect("bake extension is present");
            let result = bake::apply(&session, &request, &spec);
            py.run(c"del bpy.ops.object\n", Some(&namespace), Some(&namespace))?;
            let error = result.expect_err("injected Blender bake failure must propagate");
            assert!(
                error.to_string().contains("injected bake failure"),
                "unexpected bake error: {error}"
            );

            let metallic_value: f64 = metallic.getattr("default_value")?.extract()?;
            assert!((metallic_value - 0.7).abs() < 0.001);
            let mut image_nodes = 0;
            for node in material.getattr("node_tree")?.getattr("nodes")?.try_iter()? {
                if node?.getattr("type")?.extract::<String>()? == "TEX_IMAGE" {
                    image_nodes += 1;
                }
            }
            assert_eq!(image_nodes, 0, "temporary bake image nodes must be removed");
            Ok(())
        })
        .expect("inject bake failure and verify cleanup");
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep material setup, baking, and evaluated-output assertions together.
#[allow(clippy::too_many_lines)]
fn live_bake_replaces_surface_connected_principled_not_first_node() {
    use blr::BlendProject;
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::pyo3::types::PyAnyMethods;

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "unused-first")?;
            let material = bpy
                .getattr("data")?
                .getattr("materials")?
                .call_method1("new", ("UnusedFirstFixture",))?;
            material.setattr("use_nodes", true)?;
            let tree = material.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let links = tree.getattr("links")?;
            let output = nodes.get_item("Material Output")?;
            let surface = output.getattr("inputs")?.get_item("Surface")?;
            for link in surface.getattr("links")?.try_iter()? {
                links.call_method1("remove", (link?,))?;
            }
            let first = nodes.get_item("Principled BSDF")?;
            first
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.0_f32, 0.0, 1.0, 1.0])?;
            let active = nodes.call_method1("new", ("ShaderNodeBsdfPrincipled",))?;
            active
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.9_f32, 0.1, 0.05, 1.0])?;
            links.call_method1(
                "new",
                (active.getattr("outputs")?.get_item("BSDF")?, surface),
            )?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&material,))?;
            Ok(())
        })
        .expect("create material with unused first Principled");

    let mut recipe = AssetRecipe::cube("unused-first", [1.0; 3]);
    recipe.objects[0].name = "unused-first".into();
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"]}),
    );
    let output_dir = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(29),
        &limits,
        &cancellation,
    );
    let bake = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    bake::apply(&session, &request, &bake).expect("bake active shader");
    let glb = output_dir.path().join("unused-first.glb");
    project.export_default(&glb).expect("export baked material");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .get_item("unused-first")?;
            let mesh = object.getattr("data")?;
            let material_index = mesh
                .getattr("polygons")?
                .get_item(0)?
                .getattr("material_index")?
                .extract::<usize>()?;
            let material = mesh.getattr("materials")?.get_item(material_index)?;
            let tree = material.getattr("node_tree")?;
            let nodes = tree.getattr("nodes")?;
            let mut output = None;
            for node in nodes.try_iter()? {
                let node = node?;
                if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
                    && node.getattr("is_active_output")?.extract::<bool>()?
                {
                    output = Some(node);
                    break;
                }
            }
            let surface = output
                .ok_or_else(|| {
                    blr::pyo3::exceptions::PyValueError::new_err("active output missing")
                })?
                .getattr("inputs")?
                .get_item("Surface")?;
            let output_links = surface.getattr("links")?;
            assert_eq!(output_links.len()?, 1);
            let shader = output_links.get_item(0)?.getattr("from_node")?;
            assert_eq!(
                shader.getattr("type")?.extract::<String>()?,
                "BSDF_PRINCIPLED"
            );
            let base_color = shader.getattr("inputs")?.get_item("Base Color")?;
            assert!(base_color.getattr("is_linked")?.extract::<bool>()?);
            let image_node = base_color
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            assert_eq!(
                image_node.getattr("type")?.extract::<String>()?,
                "TEX_IMAGE"
            );
            let image_path: String = image_node
                .getattr("image")?
                .getattr("filepath")?
                .extract()?;
            assert!(image_path.contains("object_0000_base_color.png"));
            Ok(())
        })
        .expect("verify active output uses baked image");
    assert!(glb.is_file());
}

#[test]
#[ignore = "requires the pinned Blender 5.2.2 and CPython 3.13 runtime"]
// Keep evaluated material fixture setup, bake, export, and verification together.
#[allow(clippy::too_many_lines)]
fn live_bake_uses_geometry_nodes_evaluated_material_slots() {
    use blr::BlendProject;
    use blr::BlenderSession;
    use blr::pyo3::Python;
    use blr::pyo3::types::PyAnyMethods;

    Python::initialize();
    let session = Python::attach(BlenderSession::from_attached).expect("initialize Blender");
    let project = BlendProject::empty(&session).expect("create empty project");
    session
        .with_python(|access| {
            let py = access.raw_python();
            let bpy = py.import("bpy")?;
            bpy.getattr("ops")?
                .getattr("mesh")?
                .getattr("primitive_cube_add")?
                .call0()?;
            let object = bpy.getattr("context")?.getattr("object")?;
            object.setattr("name", "gn-material-override")?;
            let materials = bpy.getattr("data")?.getattr("materials")?;
            let source = materials.call_method1("new", ("SourceMaterial",))?;
            source.setattr("use_nodes", true)?;
            object
                .getattr("data")?
                .getattr("materials")?
                .call_method1("append", (&source,))?;

            let evaluated = materials.call_method1("new", ("EvaluatedMaterial",))?;
            evaluated.setattr("use_nodes", true)?;
            let shader = evaluated
                .getattr("node_tree")?
                .getattr("nodes")?
                .get_item("Principled BSDF")?;
            shader
                .getattr("inputs")?
                .get_item("Base Color")?
                .setattr("default_value", [0.1_f32, 0.8, 0.2, 1.0])?;
            shader
                .getattr("inputs")?
                .get_item("Metallic")?
                .setattr("default_value", 0.7)?;

            let group = bpy
                .getattr("data")?
                .getattr("node_groups")?
                .call_method1("new", ("BakeMaterialOverride", "GeometryNodeTree"))?;
            let interface = group.getattr("interface")?;
            interface.call_method(
                "new_socket",
                (),
                Some(&{
                    let kwargs = blr::pyo3::types::PyDict::new(py);
                    kwargs.set_item("name", "Geometry")?;
                    kwargs.set_item("in_out", "INPUT")?;
                    kwargs.set_item("socket_type", "NodeSocketGeometry")?;
                    kwargs
                }),
            )?;
            interface.call_method(
                "new_socket",
                (),
                Some(&{
                    let kwargs = blr::pyo3::types::PyDict::new(py);
                    kwargs.set_item("name", "Geometry")?;
                    kwargs.set_item("in_out", "OUTPUT")?;
                    kwargs.set_item("socket_type", "NodeSocketGeometry")?;
                    kwargs
                }),
            )?;
            let nodes = group.getattr("nodes")?;
            let input = nodes.call_method1("new", ("NodeGroupInput",))?;
            let output = nodes.call_method1("new", ("NodeGroupOutput",))?;
            let set_material = nodes.call_method1("new", ("GeometryNodeSetMaterial",))?;
            set_material
                .getattr("inputs")?
                .get_item("Material")?
                .setattr("default_value", &evaluated)?;
            let links = group.getattr("links")?;
            links.call_method1(
                "new",
                (
                    input.getattr("outputs")?.get_item("Geometry")?,
                    set_material.getattr("inputs")?.get_item("Geometry")?,
                ),
            )?;
            links.call_method1(
                "new",
                (
                    set_material.getattr("outputs")?.get_item("Geometry")?,
                    output.getattr("inputs")?.get_item("Geometry")?,
                ),
            )?;
            let modifier = object
                .getattr("modifiers")?
                .call_method1("new", ("Override", "NODES"))?;
            modifier.setattr("node_group", &group)?;
            Ok(())
        })
        .expect("create GN material override fixture");

    let mut recipe = AssetRecipe::cube("gn-material-override", [1.0; 3]);
    recipe.objects[0].name = "gn-material-override".into();
    recipe.extensions.insert(
        BAKE_EXTENSION.into(),
        serde_json::json!({"schema_version":1,"resolution":16,"samples":1,"margin":0,"maps":["BaseColor"]}),
    );
    let output_dir = tempfile::tempdir().expect("temporary output");
    let formats = [OutputFormat::Glb];
    let limits = GenerationLimits::default();
    let cancellation = CancellationToken::new();
    let request = GenerationRequest::new(
        &recipe,
        output_dir.path(),
        &formats,
        Seed(31),
        &limits,
        &cancellation,
    );
    let bake = bake::parse_bake(&recipe)
        .expect("valid bake extension parses")
        .expect("bake extension is present");
    bake::apply(&session, &request, &bake).expect("bake evaluated material");
    project
        .export_default(output_dir.path().join("gn-material-override.glb"))
        .expect("export baked material");
    session
        .with_python(|access| {
            let bpy = access.raw_python().import("bpy")?;
            let object = bpy
                .getattr("data")?
                .getattr("objects")?
                .get_item("gn-material-override")?;
            let mesh = object.getattr("data")?;
            let material_index = mesh
                .getattr("polygons")?
                .get_item(0)?
                .getattr("material_index")?
                .extract::<usize>()?;
            let materials = mesh.getattr("materials")?;
            let mut descriptions = Vec::new();
            for index in 0..materials.len()? {
                let slot = materials.get_item(index)?;
                let slot_name: String = slot.getattr("name")?.extract()?;
                let slot_shader = slot
                    .getattr("node_tree")?
                    .getattr("nodes")?
                    .get_item("Principled BSDF")?;
                let slot_metallic: f64 = slot_shader
                    .getattr("inputs")?
                    .get_item("Metallic")?
                    .getattr("default_value")?
                    .extract()?;
                descriptions.push(format!("{index}:{slot_name} metallic={slot_metallic}"));
            }
            let material = materials.get_item(material_index)?;
            let nodes = material.getattr("node_tree")?.getattr("nodes")?;
            let mut active_output = None;
            for node in nodes.try_iter()? {
                let node = node?;
                if node.getattr("type")?.extract::<String>()? == "OUTPUT_MATERIAL"
                    && node.getattr("is_active_output")?.extract::<bool>()?
                {
                    active_output = Some(node);
                    break;
                }
            }
            let surface = active_output
                .ok_or_else(|| {
                    blr::pyo3::exceptions::PyValueError::new_err("active output missing")
                })?
                .getattr("inputs")?
                .get_item("Surface")?;
            let shader = surface
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            let shader_inputs = shader.getattr("inputs")?;
            let metallic = shader_inputs
                .get_item("Metallic")?
                .getattr("default_value")?
                .extract::<f64>()?;
            assert!(
                (metallic - 0.7).abs() < 0.001,
                "polygon index {material_index}, evaluated metallic {metallic}, slots: {}",
                descriptions.join(", ")
            );
            let base_color_input = shader_inputs.get_item("Base Color")?;
            assert!(base_color_input.getattr("is_linked")?.extract::<bool>()?);
            let image_node = base_color_input
                .getattr("links")?
                .get_item(0)?
                .getattr("from_node")?;
            let image_path: String = image_node
                .getattr("image")?
                .getattr("filepath")?
                .extract()?;
            assert!(image_path.contains("object_0000_base_color.png"));
            Ok(())
        })
        .expect("verify evaluated material delivery");
}
