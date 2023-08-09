use super::Resource;
use crate::error::{Result, SimforgeError};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

pub mod export;
pub mod geometry_nodes;
// TODO: Make python mod (bpy bindings) private to this module
pub mod python;
pub mod utils;

pub use export::{
    AbcExporter, BlenderExport, BlenderExporter, DaeExporter, FbxExporter, GltfExporter,
    ObjExporter, PlyExporter, StlExporter, UsdExporter, X3dExporter,
};
pub use geometry_nodes::BlenderGeometryNodes;
use python::bpy;
pub use utils::*;

/// Static that indicates the thread in which the Python API of Blender is instantiated.
static BPY_THREAD_ID: Mutex<Option<std::thread::ThreadId>> = Mutex::new(None);

/// Blender project using the Python API of Blender.
///
///
/// # Examples
///
/// ```no_run
/// use simforge::env::resource::BlenderProject;
///
/// let blender_project = BlenderProject::empty().unwrap();
/// ```
///
/// # Remarks
///
/// The Python API of Blender is not thread-safe. Therefore, this type is neither `Send` nor `Sync`.
/// Furthermore, this type is a singleton, i.e. there can only be one instance of this type in the
/// current process to ensure the thread-safety of the Python API of Blender.
///
/// Therefore, the following examples fail to compile:
///
/// // ```compile_fail
/// // use simforge::env::resource::BlenderProject;
/// //
/// // fn trait_impls_noop_send<T: Send>() {}
/// // trait_impls_noop_send::<BlenderProject>();
/// // ```
/// //
/// // ```compile_fail
/// // use simforge::env::resource::BlenderProject;
/// //
/// // fn trait_impls_noop_sync<T: Sync>() {}
/// // trait_impls_noop_sync::<BlenderProject>();
/// // ```
#[derive(Clone, Debug)]
pub struct BlenderProject {
    /// The Python API of Blender is not thread-safe, so this type is neither `Send` nor `Sync`
    no_send_sync: std::marker::PhantomData<*const ()>,
}

impl Resource for BlenderProject {}

impl BlenderProject {
    /// Returns a new instance of `BlenderProject` for the given Blender project file.
    ///
    /// # Arguments
    ///
    /// * `filepath` - The path to the Blender project file.
    ///
    /// # Errors
    ///
    /// Returns an error if the requirements for the Python API of Blender are not met
    /// or if the singleton of this type is already instantiated in the current process.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    pub fn empty() -> Result<Self> {
        Self::try_bind_thread()?;
        verify_bpy_requirements()?;

        bpy::ops::wm::read_factory_settings(true)?;

        Ok(Self {
            no_send_sync: std::marker::PhantomData,
        })
    }

    /// Returns a new instance of `BlenderProject` from a Blender project `filepath`.
    ///
    /// # Arguments
    ///
    /// * `filepath` - The path to the Blender project file.
    ///
    /// # Errors
    ///
    /// Returns an error if the requirements for the Python API of Blender are not met
    /// or if the singleton of this type is already instantiated in the current process.
    /// Error is also returned if the given `filepath` does not point to a valid file.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    pub fn open<T: AsRef<Path>>(&self, filepath: &T) -> Result<Self> {
        Self::try_bind_thread()?;
        verify_bpy_requirements()?;

        let filepath = filepath.as_ref();
        if !filepath.is_file() {
            return Err(SimforgeError::ValueError(format!(
                "Filepath '{}' does not point to a valid file.",
                filepath.display()
            )));
        }

        bpy::ops::wm::open_mainfile(filepath.as_ref())?;

        Ok(Self {
            no_send_sync: std::marker::PhantomData,
        })
    }

    /// Saves the current Blender project to a given `filepath`.
    ///
    /// # Arguments
    ///
    /// * `filepath` - The path to the Blender project file.
    ///
    /// # Errors
    ///
    /// Returns an error if the given `filepath` is not valid.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    pub fn save<T: AsRef<Path>>(&self, filepath: &T) -> Result<PathBuf> {
        let filepath = Self::check_save_filepath(filepath)?;

        bpy::ops::wm::save_mainfile(filepath.as_ref())?;

        Ok(filepath)
    }

    /// Exports the current Blender project to a given `filepath` using a given `exporter`.
    ///
    /// # Arguments
    ///
    /// * `exporter` - The exporter configuration to use.
    /// * `filepath` - The path to the exported file.
    ///
    /// # Errors
    ///
    /// Returns an error if the given `filepath` is not valid.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    pub fn export<E: BlenderExport, T: AsRef<Path>>(
        &self,
        exporter: &E,
        filepath: &T,
    ) -> Result<PathBuf> {
        exporter.export(filepath)
    }

    /// Exports the current Blender project to a given `filepath`. The exporter is determined
    /// by the file extension of the given `filepath` and used with default settings.
    ///
    /// # Arguments
    ///
    /// * `filepath` - The path to the exported file.
    ///
    /// # Errors
    ///
    /// Returns an error if the given `filepath` is not valid or if it cannot be mapped to a
    /// supported exporter.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    pub fn export_default<T: AsRef<Path>>(&self, filepath: &T) -> Result<PathBuf> {
        BlenderExporter::from_filepath_extension(filepath)?.export(filepath)
    }

    fn check_save_filepath<T: AsRef<Path>>(filepath: &T) -> Result<PathBuf> {
        let filepath = filepath.as_ref();

        if filepath.as_os_str().is_empty() {
            return Err(SimforgeError::ValueError(
                "Filepath cannot be empty".to_string(),
            ));
        }

        if filepath.is_dir() {
            return Err(SimforgeError::ValueError(format!(
                "Filepath cannot be a directory: '{}'",
                filepath.display()
            )));
        }

        match filepath.extension() {
            Some(invalid_ext) if invalid_ext.to_ascii_lowercase() != "blend" => {
                Err(SimforgeError::ValueError(format!(
                    "Invalid file extension (expected: 'blend', actual: '{invalid_ext}')",
                    invalid_ext = invalid_ext.to_str().unwrap()
                )))
            }
            _ => Ok(filepath.with_extension("blend")),
        }
    }

    fn try_bind_thread() -> Result<()> {
        let mut bpy_thread_id = BPY_THREAD_ID.lock().unwrap();
        match *bpy_thread_id {
            Some(current_thread_id) => {
                if current_thread_id != std::thread::current().id() {
                    return Err(SimforgeError::ValueError(
                        "Cannot re-instantiate the Python API of Blender in a new thread after it has been \
                         instantiated in a different thread."
                            .to_string(),
                    ));
                }
            }
            None => {
                *bpy_thread_id = Some(std::thread::current().id());
            }
        }

        Ok(())
    }
}

impl Default for BlenderProject {
    /// Returns a new instance of `BlenderProject` with the default factory settings loaded.
    ///
    /// # Panics
    ///
    /// The instantiation panics if the requirements for the Python API of Blender are not met
    /// or if the singleton of this type is already instantiated in the current process.
    /// Furthermore, exceptions from the Python API of Blender are propagated.
    fn default() -> Self {
        Self::try_bind_thread().unwrap();
        verify_bpy_requirements().unwrap();

        bpy::ops::wm::read_factory_settings(false).unwrap();

        Self {
            no_send_sync: std::marker::PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(dead_code, unused_variables, unused_imports)]
    use super::{
        python::{enums::*, types::*},
        *,
    };
    use pyo3::Python;
    use std::{fmt::Debug, path::Path};
    use tempfile::tempdir;

    #[test]
    fn tmp() -> Result<()> {
        let blender = BlenderProject::default();

        Python::with_gil(|py| -> Result<()> {
            // Remove all objects
            let objects = bpy::data::objects()?;
            for &object in objects.values(py)?.iter() {
                objects.remove(py, &object.into(), true, true, true)?;
            }

            // Create a new object
            Object::new_primitive_ico_sphere(
                py,
                1,
                1.0,
                true,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [2.0, 2.0, 1.0],
            )?;

            // Append another primitive to the mesh of this object
            Mesh::try_from_active()?.add_primitive_cube(
                py,
                1.0,
                true,
                [0.0, 0.0, 1.5],
                [0.0, 0.0, 2.0],
                [1.0, 1.0, 2.0],
            )?;

            // Export as GLTF to test the result
            blender.export_default(&Path::new("target/test.gltf"))?;

            Ok(())
        })?;

        Ok(())
    }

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
        assert!(is_current_thread_compatible());

        // Arrange + Act
        let blender1 = BlenderProject::empty();
        let blender2 = BlenderProject::empty();

        // Assert
        assert!(blender1.is_ok());
        assert!(blender2.is_ok());
        assert!(is_current_thread_compatible());

        drop(blender1);
        drop(blender2);

        std::thread::spawn(|| {
            // Arrange + Act
            let blender3 = BlenderProject::empty();
            // Assert
            assert!(blender3.is_err());
            assert!(!is_current_thread_compatible())
        })
        .join()
        .unwrap();

        Ok(())
    }

    pub(crate) fn parse_version() -> Result<()> {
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

    pub(crate) fn export() -> Result<()> {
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
