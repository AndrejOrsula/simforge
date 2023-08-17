//! Rust bindings for the Python API of Blender.
use crate::{
    error::{BlenderError, Result},
    export::{BlenderExport, BlenderExporter},
    python::bpy,
    utils::requirements::verify_bpy_requirements,
};
use std::path::{Path, PathBuf};

/// Blender project using the Python API of Blender.
///
///
/// # Examples
///
/// // ```no_run
/// // use blrs::BlenderProject;
/// //
/// // let blender_project = BlenderProject::empty().unwrap();
/// // ```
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
/// // use blrs::BlenderProject;
/// //
/// // fn trait_impls_noop_send<T: Send>() {}
/// // trait_impls_noop_send::<BlenderProject>();
/// // ```
/// //
/// // ```compile_fail
/// // use blrs::BlenderProject;
/// //
/// // fn trait_impls_noop_sync<T: Sync>() {}
/// // trait_impls_noop_sync::<BlenderProject>();
/// // ```
#[derive(Clone, Debug)]
pub struct BlenderProject {
    /// The Python API of Blender is not thread-safe, so this type is neither `Send` nor `Sync`
    no_send_sync: std::marker::PhantomData<*const ()>,
}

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
        Self::ensure_thread_safety()?;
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
        Self::ensure_thread_safety()?;
        verify_bpy_requirements()?;

        let filepath = filepath.as_ref();
        if !filepath.is_file() {
            return Err(BlenderError::ValueError(format!(
                "Filepath '{}' does not point to a valid file.",
                filepath.display()
            )));
        }

        bpy::ops::wm::open_mainfile(filepath)?;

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
            return Err(BlenderError::ValueError(
                "Filepath cannot be empty".to_string(),
            ));
        }

        if filepath.is_dir() {
            return Err(BlenderError::ValueError(format!(
                "Filepath cannot be a directory: '{}'",
                filepath.display()
            )));
        }

        match filepath.extension() {
            Some(invalid_ext) if invalid_ext.to_ascii_lowercase() != "blend" => {
                Err(BlenderError::ValueError(format!(
                    "Invalid file extension (expected: 'blend', actual: '{invalid_ext}')",
                    invalid_ext = invalid_ext.to_str().unwrap()
                )))
            }
            _ => Ok(filepath.with_extension("blend")),
        }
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
        Self::ensure_thread_safety().unwrap();
        verify_bpy_requirements().unwrap();

        bpy::ops::wm::read_factory_settings(false).unwrap();

        Self {
            no_send_sync: std::marker::PhantomData,
        }
    }
}
