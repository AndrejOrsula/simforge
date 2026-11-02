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
    let node = mat
        .getattr("node_tree")?
        .getattr("nodes")?
        .get_item("Principled BSDF")?;
    let inputs = node.getattr("inputs")?;
    inputs
        .get_item("Base Color")?
        .setattr("default_value", material.base_color)?;
    inputs
        .get_item("Alpha")?
        .setattr("default_value", material.base_color[3])?;
    inputs
        .get_item("Metallic")?
        .setattr("default_value", material.metallic)?;
    inputs
        .get_item("Roughness")?
        .setattr("default_value", material.roughness)?;
    let _ = py;
    Ok(mat)
}

pub(super) fn read_material(material: &Bound<'_, PyAny>) -> PyResult<Material> {
    let node = material
        .getattr("node_tree")?
        .getattr("nodes")?
        .get_item("Principled BSDF")?;
    let inputs = node.getattr("inputs")?;
    Ok(Material {
        base_color: inputs
            .get_item("Base Color")?
            .getattr("default_value")?
            .extract()?,
        metallic: inputs
            .get_item("Metallic")?
            .getattr("default_value")?
            .extract()?,
        roughness: inputs
            .get_item("Roughness")?
            .getattr("default_value")?
            .extract()?,
    })
}
