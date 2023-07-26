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

pub struct BlenderResource {
    pub filepath: String,
    pub name: String,
    pub version: String,
    pub version_major: u8,
    pub version_minor: u8,
    pub version_patch: u8,
}

impl BlenderResource {
    pub fn new(filepath: &str) -> Result<Self> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use export::tests as export_tests;
    use utils::tests as utils_tests;

    /// All tests must be run sequentially because the Python API of Blender is not thread-safe
    #[test]
    fn blender() -> Result<()> {
        autoupdate_blender_binary_path()?;
        utils_tests::version()?;
        export_tests::export()?;
        Ok(())
    }

    #[test]
    fn required_python_version() -> Result<()> {
        const REQUIRED_PYTHON_VERSION: (u8, u8) = (3, 10);
        Python::with_gil(|py| {
            let py_version = py.version_info();
            assert!(
                py_version == REQUIRED_PYTHON_VERSION,
                "The Python module of Blender (`bpy`) requires Python {}.{} but the current version is {}.{}",
                REQUIRED_PYTHON_VERSION.0,
                REQUIRED_PYTHON_VERSION.1,
                py_version.major,
                py_version.minor
            );
        });
        Ok(())
    }
}
