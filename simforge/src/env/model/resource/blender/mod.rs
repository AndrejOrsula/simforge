use super::Resource;
use pyo3::prelude::*;

pub mod export;
pub mod geometry_nodes;

pub use geometry_nodes::BlenderGeometryNodes;

pub trait BlenderProject: Resource {
    fn export(&self) -> Result<(), String> {
        Ok(())
    }

    // fn import_bpy(&self, bpy: &PyAny) -> Result<(), String> {
    //     // let bpy = bpy.to_object(self.py());
    //     // let bpy = bpy.getattr("data").unwrap();
    //     // let bpy = bpy.getattr("objects").unwrap();
    //     // let bpy = bpy.getattr("keys").unwrap();
    //     // let bpy = bpy.call0().unwrap();
    //     // let bpy = bpy.extract::<Vec<String>>().unwrap();
    //     // println!("{:?}", bpy);
    //     Ok(())
    // }

    // fn import_bpy() -> PyResult<()> {
    // Maybe not, this is for new modules
    // pyo3::append_to_inittab!(foo); // This is an alternative to the code below
    //     Python::with_gil(|py| {
    //         // Create new module
    //         let foo_module = PyModule::new(py, "foo")?;
    //         foo_module.add_function(wrap_pyfunction!(add_one, foo_module)?)?;

    //         // Import and get sys.modules
    //         let sys = PyModule::import(py, "sys")?;
    //         let py_modules: &PyDict = sys.getattr("modules")?.downcast()?;

    //         // Insert foo into sys.modules
    //         py_modules.set_item("foo", foo_module)?;

    //         // Now we can import + run our python code
    //         Python::run(py, "import foo; foo.add_one(6)", None, None)
    //     })
    // }

    // fn get_blender_version(&self) -> Result<String, String> {

    // }
}
