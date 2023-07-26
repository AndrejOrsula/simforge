use crate::utils::SimforgeError;
use derive_builder::Builder;
use pyo3::{intern, types::PyDict, Py, PyObject, Python, ToPyObject};
use simforge_derive::StructIntoPyDict;
use std::{
    convert::From,
    fmt::{self, Debug, Display},
};

#[derive(Clone, Debug, Builder, StructIntoPyDict)]
#[builder(default, build_fn(error = "SimforgeError"))]
pub struct IsaacSimConfig {
    pub headless: bool,
    #[builder(setter(strip_option))]
    pub active_gpu: Option<u32>,
    pub physics_gpu: u32,
    pub multi_gpu: bool,
    pub sync_loads: bool,
    pub width: u32,
    pub height: u32,
    pub window_width: u32,
    pub window_height: u32,
    pub display_options: u32,
    pub subdiv_refinement_level: u32,
    #[builder(setter(into))]
    pub renderer: IsaacSimRenderer,
    pub anti_aliasing: u32,
    pub samples_per_pixel_per_frame: u32,
    pub denoiser: bool,
    pub max_bounces: u32,
    pub max_specular_transmission_bounces: u32,
    pub max_volume_bounces: u32,
    #[builder(setter(into, strip_option))]
    pub open_usd: Option<String>,
    #[builder(setter(into, strip_option))]
    pub livesync_usd: Option<String>,
    pub fast_shutdown: bool,
}

impl Default for IsaacSimConfig {
    fn default() -> Self {
        Self {
            headless: true,
            active_gpu: None,
            physics_gpu: 0,
            multi_gpu: true,
            sync_loads: true,
            width: 1280,
            height: 720,
            window_width: 1440,
            window_height: 900,
            display_options: 3094,
            subdiv_refinement_level: 0,
            renderer: IsaacSimRenderer::default(),
            anti_aliasing: 3,
            samples_per_pixel_per_frame: 64,
            denoiser: true,
            max_bounces: 4,
            max_specular_transmission_bounces: 6,
            max_volume_bounces: 4,
            open_usd: None,
            livesync_usd: None,
            fast_shutdown: true,
        }
    }
}

impl From<IsaacSimConfig> for IsaacSimConfigBuilder {
    fn from(value: IsaacSimConfig) -> Self {
        Self {
            headless: Some(value.headless),
            active_gpu: Some(value.active_gpu),
            physics_gpu: Some(value.physics_gpu),
            multi_gpu: Some(value.multi_gpu),
            sync_loads: Some(value.sync_loads),
            width: Some(value.width),
            height: Some(value.height),
            window_width: Some(value.window_width),
            window_height: Some(value.window_height),
            display_options: Some(value.display_options),
            subdiv_refinement_level: Some(value.subdiv_refinement_level),
            renderer: Some(value.renderer),
            anti_aliasing: Some(value.anti_aliasing),
            samples_per_pixel_per_frame: Some(value.samples_per_pixel_per_frame),
            denoiser: Some(value.denoiser),
            max_bounces: Some(value.max_bounces),
            max_specular_transmission_bounces: Some(value.max_specular_transmission_bounces),
            max_volume_bounces: Some(value.max_volume_bounces),
            open_usd: Some(value.open_usd),
            livesync_usd: Some(value.livesync_usd),
            fast_shutdown: Some(value.fast_shutdown),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyo3::{types::PyDict, Py, Python};

    #[test]
    fn struct_into_pydict() {
        // Arrange
        let cfg = IsaacSimConfig::default();

        // Act
        let pydict: Py<PyDict> = cfg.into();

        // Assert
        let value: bool = Python::with_gil(|py| {
            pydict
                .as_ref(py)
                .get_item(intern!(py, "headless"))
                .unwrap()
                .extract()
                .unwrap()
        });
        assert_eq!(value, true);
    }
}

#[derive(Clone, Debug)]
pub enum IsaacSimRenderer {
    RayTracedLighting,
    PathTracing,
}

impl Default for IsaacSimRenderer {
    fn default() -> Self {
        Self::RayTracedLighting
    }
}

impl Display for IsaacSimRenderer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::RayTracedLighting => write!(f, "RayTracedLighting"),
            Self::PathTracing => write!(f, "PathTracing"),
        }
    }
}

impl ToPyObject for IsaacSimRenderer {
    fn to_object(&self, py: Python<'_>) -> PyObject {
        self.to_string().to_object(py)
    }
}
