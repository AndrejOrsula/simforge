use super::{
    bpy,
    bpy::context::TempOverride,
    enums::{Alignment, ObjectMode, ObjectType},
    Mesh, Object, ID,
};
use crate::error::{Result, SimforgeError};
use pyo3::{intern, types::PyDict, Python};

fn override_context<'py>(py: Python<'py>, mesh: &Mesh) -> Result<TempOverride<'py>> {
    // Get the object associated with the mesh
    let mesh_name = mesh.name_full(py)?;
    let object =
        bpy::data::objects()?
            .values(py)?
            .into_iter()
            .find_map(|obj| -> Option<Result<Object>> {
                let object: Object = obj.into();
                match object.object_type(py) {
                    Ok(ObjectType::Mesh) => match object.name_full(py) {
                        Ok(name) => {
                            if name == mesh_name {
                                Some(Ok(object))
                            } else {
                                None
                            }
                        }
                        Err(e) => Some(Err(e)),
                    },
                    _ => None,
                }
            });
    let object = match object {
        Some(Ok(object)) => object,
        Some(Err(e)) => return Err(e),
        None => {
            return Err(SimforgeError::ValueError(
                "Mesh is not associated to any object".to_string(),
            ))
        }
    };

    // Change the active object to the mesh
    let overrides = PyDict::new(py);
    overrides.set_item(intern!(py, "active_object"), &object)?;
    let temp_override = TempOverride::new(py, &overrides)?;

    // Change the mode to edit mode
    object.set_mode(py, ObjectMode::Edit)?;

    Ok(temp_override)
}

impl Mesh {
    pub fn add_primitive_circle(
        &self,
        py: Python,
        vertices: u32,
        radius: f32,
        fill_type: &str,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_circle_add(
            py,
            vertices,
            radius,
            fill_type,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_cone(
        &self,
        py: Python,
        vertices: u32,
        radius1: f32,
        radius2: f32,
        depth: f32,
        end_fill_type: &str,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_cone_add(
            py,
            vertices,
            radius1,
            radius2,
            depth,
            end_fill_type,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_cube(
        &self,
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_cube_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_cylinder(
        &self,
        py: Python,
        vertices: u32,
        radius: f32,
        depth: f32,
        end_fill_type: &str,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_cylinder_add(
            py,
            vertices,
            radius,
            depth,
            end_fill_type,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_grid(
        &self,
        py: Python,
        x_subdivisions: u32,
        y_subdivisions: u32,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_grid_add(
            py,
            x_subdivisions,
            y_subdivisions,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_ico_sphere(
        &self,
        py: Python,
        subdivisions: u32,
        radius: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_ico_sphere_add(
            py,
            subdivisions,
            radius,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_monkey(
        &self,
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_monkey_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_plane(
        &self,
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_plane_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }

    pub fn add_primitive_torus(
        &self,
        py: Python,
        location: [f32; 3],
        rotation: [f32; 3],
        major_segments: u32,
        minor_segments: u32,
        mode: &str,
        major_radius: f32,
        minor_radius: f32,
        abso_major_rad: f32,
        abso_minor_rad: f32,
        generate_uvs: bool,
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_torus_add(
            py,
            Alignment::World,
            location,
            rotation,
            major_segments,
            minor_segments,
            mode,
            major_radius,
            minor_radius,
            abso_major_rad,
            abso_minor_rad,
            generate_uvs,
        )
    }

    pub fn add_primitive_uv_sphere(
        &self,
        py: Python,
        segments: u32,
        ring_count: u32,
        radius: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<()> {
        let _context_override = override_context(py, self)?;
        bpy::ops::mesh::with_gil::primitive_uv_sphere_add(
            py,
            segments,
            ring_count,
            radius,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )
    }
}
