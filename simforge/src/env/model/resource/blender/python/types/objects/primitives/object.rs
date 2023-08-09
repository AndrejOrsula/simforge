use super::{
    bpy,
    enums::{Alignment, ObjectMode},
    Object,
};
use crate::error::Result;
use pyo3::Python;

fn override_context<'py>(py: Python<'py>) -> Result<()> {
    let obj = Object::from_active()?;
    if !obj.is_none(py) {
        obj.set_mode(py, ObjectMode::Object)?;
    }
    Ok(())
}

impl Object {
    pub fn new_primitive_circle(
        py: Python,
        vertices: u32,
        radius: f32,
        fill_type: &str,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_cone(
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
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_cube(
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
        bpy::ops::mesh::with_gil::primitive_cube_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_cylinder(
        py: Python,
        vertices: u32,
        radius: f32,
        depth: f32,
        end_fill_type: &str,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_grid(
        py: Python,
        x_subdivisions: u32,
        y_subdivisions: u32,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_ico_sphere(
        py: Python,
        subdivisions: u32,
        radius: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_monkey(
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
        bpy::ops::mesh::with_gil::primitive_monkey_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_plane(
        py: Python,
        size: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
        bpy::ops::mesh::with_gil::primitive_plane_add(
            py,
            size,
            calc_uvs,
            false,
            Alignment::World,
            location,
            rotation,
            scale,
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_torus(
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
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }

    pub fn new_primitive_uv_sphere(
        py: Python,
        segments: u32,

        ring_count: u32,
        radius: f32,
        calc_uvs: bool,
        location: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> Result<Self> {
        override_context(py)?;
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
        )?;
        Ok(Self::from_active()?)
    }
}
