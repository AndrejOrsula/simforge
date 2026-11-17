//! Recipe materials as Blender Principled BSDF materials.

use blr::pyo3::prelude::*;
use simforge_core::Material;

pub(super) fn assign_material(
    py: Python<'_>,
    bpy: &Bound<'_, PyAny>,
    object: &Bound<'_, PyAny>,
    material: Material,
) -> PyResult<()> {
    let slots = object.getattr("data")?.getattr("materials")?;
    slots.call_method0("clear")?;
    let name = format!(
        "SimForgeMaterial_{}",
        object.getattr("name")?.extract::<String>()?
    );
    let mat = make_material(py, bpy, &name, material)?;
    slots.call_method1("append", (&mat,))?;
    Ok(())
}

pub(crate) fn make_material<'py>(
    py: Python<'py>,
    bpy: &Bound<'py, PyAny>,
    name: &str,
    material: Material,
) -> PyResult<Bound<'py, PyAny>> {
    let mat = bpy
        .getattr("data")?
        .getattr("materials")?
        .call_method1("new", (name,))?;
    mat.setattr("diffuse_color", material.base_color)?;
    mat.setattr("use_nodes", true)?;
    set_principled_inputs(&mat, material)?;
    let _ = py;
    Ok(mat)
}

pub(super) fn read_material(material: &Bound<'_, PyAny>) -> PyResult<Material> {
    let inputs = principled_bsdf_inputs(material)?;
    Ok(Material {
        base_color: get_input(&inputs, "Base Color")?,
        metallic: get_input(&inputs, "Metallic")?,
        roughness: get_input(&inputs, "Roughness")?,
    })
}

/// Returns the `inputs` collection of a material's `Principled BSDF` shader node.
fn principled_bsdf_inputs<'py>(material: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    material
        .getattr("node_tree")?
        .getattr("nodes")?
        .get_item("Principled BSDF")?
        .getattr("inputs")
}

/// Populates the `Principled BSDF` input sockets from a recipe [`Material`].
fn set_principled_inputs(mat: &Bound<'_, PyAny>, material: Material) -> PyResult<()> {
    let inputs = principled_bsdf_inputs(mat)?;
    set_input(&inputs, "Base Color", material.base_color)?;
    for (socket, value) in [
        ("Alpha", material.base_color[3]),
        ("Metallic", material.metallic),
        ("Roughness", material.roughness),
    ] {
        set_input(&inputs, socket, value)?;
    }
    Ok(())
}

/// Sets the `default_value` of a named shader node input socket.
fn set_input<'py, V>(inputs: &Bound<'py, PyAny>, name: &str, value: V) -> PyResult<()>
where
    V: IntoPyObject<'py>,
{
    inputs.get_item(name)?.setattr("default_value", value)
}

/// Extracts the `default_value` of a named shader node input socket.
fn get_input<'py, T>(inputs: &Bound<'py, PyAny>, name: &str) -> PyResult<T>
where
    T: FromPyObjectOwned<'py>,
{
    inputs
        .get_item(name)?
        .getattr("default_value")?
        .extract()
        .map_err(Into::into)
}
