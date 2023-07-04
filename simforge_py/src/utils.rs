use pyo3::prelude::*;

/// Create a new Python submodule and add it to the parent module.
///
/// # Arguments
///
/// * `py` - The Python GIL token.
/// * `parent_module` - The parent Python module.
/// * `module` - The name of the new Python module or Rust `module_path!()`, where the last segment
/// is the name of the new Python module.
pub(crate) fn new_submodule<'a>(
    py: Python<'a>,
    parent_module: &'a PyModule,
    module: &str,
) -> PyResult<&'a PyModule> {
    let module_name = if let Some((_, submodule)) = module.rsplit_once("::") {
        submodule
    } else {
        module
    };
    let module = PyModule::new(py, module_name)?;
    parent_module.add_submodule(module)?;
    py.import("sys")?
        .getattr("modules")?
        .set_item(format!("{}.{}", parent_module.name()?, module_name), module)?;

    Ok(module)
}
