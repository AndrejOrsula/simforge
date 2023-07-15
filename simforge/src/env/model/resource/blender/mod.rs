use super::Resource;
use crate::{bind_python, utils::Result};
// use pyo3::prelude::*;
use pyo3::{
    types::{PyAny, PyDict, PyModule, PyTuple},
    Python,
};

pub mod export;
pub mod geometry_nodes;
pub mod utils;

pub use export::{
    AbcExporter, BlenderExport, BlenderExporter, DaeExporter, FbxExporter, GltfExporter,
    ObjExporter, PlyExporter, StlExporter, UsdExporter, X3dExporter,
};
pub use geometry_nodes::BlenderGeometryNodes;
pub use utils::*;

pub trait BlenderProject: Resource {
    // fn open(filepath: &str) -> Result<Self> {

    // }

    fn save(&self) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::tempdir;

    /// All tests are run sequentially because the Python API of Blender is not thread-safe
    #[test]
    fn blender() -> Result<()> {
        autoupdate_blender_binary_path()?;
        version()?;
        export()?;
        Ok(())
    }

    fn version() -> Result<()> {
        // Act
        let version = bpy_version()?;
        let version_major = bpy_version_major()?;
        let version_minor = bpy_version_minor()?;
        let version_patch = bpy_version_patch()?;
        let version_string = bpy_version_string()?;

        // Assert
        assert_eq!(version_major, version[0]);
        assert_eq!(version_minor, version[1]);
        assert_eq!(version_patch, version[2]);
        assert_eq!(
            version_string
                .split(".")
                .map(|v| v.parse::<u8>().unwrap())
                .collect::<Vec<_>>(),
            version
        );

        Ok(())
    }

    fn export() -> Result<()> {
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
}
