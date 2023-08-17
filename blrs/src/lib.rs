//! Rust bindings for the Python API of Blender.
pub mod export;
pub mod import;
pub mod project;
pub mod python;
pub mod utils;

/// Prelude module for the blrs crate that re-exports the most commonly used items.
pub mod prelude {
    pub use crate::error::BlenderError;
    pub use crate::project::BlenderProject;
    pub use crate::python::bpy;
    pub use crate::types::{BpyID, BpyStruct, CollectionImpl, CurveImpl};
}

pub use project::BlenderProject;
pub use python::{bpy, enums, types};
pub use utils::error;

#[cfg(test)]
mod tests {
    #![allow(dead_code, unused_variables, unused_imports)]
    use crate::python::{modifiers::NodesModifier, objects::TextCurve};

    use super::{
        export::{
            AbcExporter, BlenderExport, DaeExporter, FbxExporter, GltfExporter, ObjExporter,
            PlyExporter, StlExporter, UsdExporter, X3dExporter,
        },
        project::*,
        python::{bpy, enums::*, types::*},
        utils::{error::*, thread_safety::*, versions::*},
    };
    use pyo3::{
        types::{PyDict, PyModule},
        Python,
    };
    use std::{fmt::Debug, path::Path};
    use tempfile::tempdir;

    #[test]
    fn tmp() -> Result<()> {
        let blender = BlenderProject::empty()?;

        let moduleplate_code = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/moduleplate.py"));

        Python::with_gil(|py| -> Result<()> {
            let globals = PyDict::new(py);
            globals.set_item("bpy", PyModule::import(py, "bpy")?)?;
            py.run(moduleplate_code, Some(globals), None)?;

            // Create a new object (sphere)
            // let object = Object::new_mesh_primitive_ico_sphere(
            //     py,
            //     3,
            //     1.0,
            //     true,
            //     [0.0, 0.0, 0.0],
            //     [0.0, 0.0, 0.0],
            //     [1.0, 1.0, 1.0],
            // )?;
            let object = Object::new_mesh(py, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0])?;

            let module_plate_modifier = bpy::data::node_groups()?.get(py, "ModulePlate")?;
            let modifier = object
                .modifiers(py)?
                .new(py, "module_plate", ModifierType::Nodes)?;
            let mut nodes_modifier: NodesModifier = modifier.try_into()?;
            nodes_modifier.set_node_group(py, &module_plate_modifier)?;

            nodes_modifier.set_input_attribute(py, "module_count_x", 2)?;
            nodes_modifier.set_input_attribute(py, "module_count_y", 2)?;
            nodes_modifier.set_input_attribute(py, "holes_enable", true)?;

            let text = Object::new_text(py, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])?;
            let mut text: TextCurve = text.try_into()?;
            text.set_body(py, "version 1")?;
            text.set_size(py, 0.1)?;

            // let mut mesh: Mesh = object.try_into()?;
            // mesh.update(py, true, true)?;

            // Export as GLTF to test the result
            blender.export_default(&Path::new("target/test.gltf"))?;
            blender.save(&Path::new("target/test.blend"))?;

            println!("object: {}", object);

            Ok(())
        })?;

        Ok(())
    }

    // #[test]
    // fn tmp() -> Result<()> {
    //     let blender = BlenderProject::default();

    //     Python::with_gil(|py| -> Result<()> {
    //         // // Remove all objects
    //         // let objects = bpy::data::objects()?;
    //         // for &object in objects.values(py)?.iter() {
    //         //     objects.remove(py, &object.into(), true, true, true)?;
    //         // }

    //         // Create a new object
    //         let mut object = Object::new_mesh_primitive_ico_sphere(
    //             py,
    //             3,
    //             1.0,
    //             true,
    //             [0.0, 0.0, 0.0],
    //             [0.0, 0.0, 0.0],
    //             [1.0, 1.0, 1.0],
    //         )?;
    //         Mesh::try_from_active()?.shade_smooth(py)?;

    //         // Append another primitive to the mesh of this object
    //         Mesh::try_from_active()?.add_primitive_cube(
    //             py,
    //             1.0,
    //             true,
    //             [0.0, 0.0, 1.5],
    //             [0.0, 0.0, 2.0],
    //             [1.0, 1.0, 2.0],
    //         )?;

    //         bpy::ops::object::mode_set(ObjectMode::Object, false)?;

    //         println!("object location: {:?}", object.scale(py)?);

    //         // let mut object = Object::from_active()?;
    //         // object.setattr(py, "scale", [1.0, 1.0, 2.0])?;
    //         object.set_scale(py, [1.0, 1.0, 2.0])?;
    //         object.set_rotation_euler(py, [1.0, 0.0, 0.0])?;

    //         let obs = bpy::data::objects()?.find(py, "Cube")?;

    //         // Export as GLTF to test the result
    //         blender.export_default(&Path::new("target/test.gltf"))?;

    //         Ok(())
    //     })?;

    //     Ok(())
    // }

    // #[test]
    // fn trait_impls() {
    //     // Arrange
    //     fn trait_impls_noop<T: Sized + Unpin + Clone + Debug>() {}

    //     // Act (successful compilation serves as the assertion)
    //     trait_impls_noop::<BlenderProject>();
    // }

    // /// All tests must be run sequentially because the Python API of Blender is not thread-safe
    // #[test]
    // fn blender() -> Result<()> {
    //     thread_safety()?;
    //     parse_version()?;
    //     export()?;
    //     Ok(())
    // }

    fn thread_safety() -> Result<()> {
        // Assert (any thread is compatible before the first instantiation)
        assert!(is_current_thread_bpy_safe());

        // Arrange + Act
        let blender1 = BlenderProject::empty();
        let blender2 = BlenderProject::empty();

        // Assert
        assert!(blender1.is_ok());
        assert!(blender2.is_ok());
        assert!(is_current_thread_bpy_safe());

        drop(blender1);
        drop(blender2);

        std::thread::spawn(|| {
            // Arrange + Act
            let blender3 = BlenderProject::empty();
            // Assert
            assert!(blender3.is_err());
            assert!(!is_current_thread_bpy_safe())
        })
        .join()
        .unwrap();

        Ok(())
    }

    fn parse_version() -> Result<()> {
        // Act
        let version = bpy_version()?;
        let version_major = bpy_version_major()?;
        let version_minor = bpy_version_minor()?;
        let version_patch = bpy_version_patch()?;

        // Assert
        assert_eq!(version_major, version.major as u8);
        assert_eq!(version_minor, version.minor as u8);
        assert_eq!(version_patch, version.patch as u8);
        Ok(())
    }

    fn export() -> Result<()> {
        // Arrange
        let blender = BlenderProject::default();

        // Act + Assert
        export_default(&blender)?;
        export_default_from_extension(&blender)?;
        export_with_builder(&blender)?;
        export_invalid_filepath(&blender);

        fn export_default(blender: &BlenderProject) -> Result<()> {
            // Arrange
            let tempdir = tempdir().unwrap();
            let dirpath = tempdir.path();

            fn test_with<T: BlenderExport + Default>(
                blender: &BlenderProject,
                dirpath: &Path,
            ) -> Result<()> {
                // Arrange
                let exporter = T::default();
                let filepath = dirpath.join(format!("test.{}", exporter.extension()));

                // Act
                let result_filepath = blender.export(&exporter, &filepath)?;

                // Assert
                assert_eq!(result_filepath, filepath);
                Ok(())
            }
            test_with::<AbcExporter>(blender, dirpath)?;
            test_with::<DaeExporter>(blender, dirpath)?;
            test_with::<FbxExporter>(blender, dirpath)?;
            test_with::<GltfExporter>(blender, dirpath)?;
            test_with::<ObjExporter>(blender, dirpath)?;
            test_with::<PlyExporter>(blender, dirpath)?;
            test_with::<StlExporter>(blender, dirpath)?;
            test_with::<UsdExporter>(blender, dirpath)?;
            test_with::<X3dExporter>(blender, dirpath)?;
            Ok(())
        }

        fn export_default_from_extension(blender: &BlenderProject) -> Result<()> {
            // Arrange
            let tempdir = tempdir().unwrap();
            let dirpath = tempdir.path();

            fn test_with<T: BlenderExport + Default>(
                blender: &BlenderProject,
                dirpath: &Path,
            ) -> Result<()> {
                // Arrange
                let filepath = dirpath.join(format!("test.{}", T::EXTENSIONS[0]));

                // Act
                let result_filepath = blender.export_default(&filepath)?;

                // Assert
                assert_eq!(result_filepath, filepath);
                Ok(())
            }
            test_with::<AbcExporter>(blender, dirpath)?;
            test_with::<DaeExporter>(blender, dirpath)?;
            test_with::<FbxExporter>(blender, dirpath)?;
            test_with::<GltfExporter>(blender, dirpath)?;
            test_with::<ObjExporter>(blender, dirpath)?;
            test_with::<PlyExporter>(blender, dirpath)?;
            test_with::<StlExporter>(blender, dirpath)?;
            test_with::<UsdExporter>(blender, dirpath)?;
            test_with::<X3dExporter>(blender, dirpath)?;
            Ok(())
        }

        fn export_with_builder(blender: &BlenderProject) -> Result<()> {
            // Arrange
            let tempdir = tempdir().unwrap();
            let dirpath = tempdir.path();
            let filepath = dirpath.join("test");

            macro_rules! test_with {
                ($exporter:ty) => {
                    // Arrange
                    let exporter = <$exporter>::builder().check_existing(false).build()?;

                    // Act
                    let result_filepath = blender.export(&exporter, &filepath)?;

                    // Assert
                    assert_eq!(
                        result_filepath.to_str().unwrap(),
                        format!(
                            "{filepath}.{ext}",
                            filepath = filepath.display(),
                            ext = exporter.extension()
                        )
                    );
                };
            }
            test_with!(AbcExporter);
            test_with!(DaeExporter);
            test_with!(FbxExporter);
            test_with!(GltfExporter);
            test_with!(ObjExporter);
            test_with!(PlyExporter);
            test_with!(StlExporter);
            test_with!(UsdExporter);
            test_with!(X3dExporter);
            Ok(())
        }

        fn export_invalid_filepath(blender: &BlenderProject) {
            // Arrange
            let dir = tempdir().unwrap();
            let dirpath = dir.path();

            // Act + Assert (invalid filepath - existing directory)
            let result = blender.export(&StlExporter::default(), &dirpath);
            assert!(result.is_err());

            // Act + Assert (invalid filepath - invalid extension)
            let result = blender.export(&ObjExporter::default(), &dirpath.join("test.stl"));
            assert!(result.is_err());

            // Act + Assert (invalid filepath - unsupported extension)
            let result = blender.export_default(&dirpath.join("test.txt"));
            assert!(result.is_err());

            // Act + Assert (invalid filepath - no extension)
            let result = blender.export_default(&dirpath.join("test"));
            assert!(result.is_err());
        }

        Ok(())
    }
}
