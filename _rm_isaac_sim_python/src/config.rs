use crate::{error::IsaacSimError, Renderer};
use builder_derive_more::IntoBuilder;
use derive_builder::Builder;
use pyo3_derive_more::StructIntoPyDict;

#[derive(Debug, Clone, Builder, IntoBuilder, StructIntoPyDict)]
#[builder(default, build_fn(error = "IsaacSimError"))]
pub struct SimulationConfig {
    #[builder(setter(strip_option))]
    pub active_gpu: Option<u32>,
    pub anti_aliasing: u32,
    pub denoiser: bool,
    pub display_options: u32,
    pub fast_shutdown: bool,
    pub headless: bool,
    pub height: u32,
    #[builder(setter(into, strip_option))]
    pub livesync_usd: Option<String>,
    pub max_bounces: u32,
    pub max_specular_transmission_bounces: u32,
    pub max_volume_bounces: u32,
    pub multi_gpu: bool,
    #[builder(setter(into, strip_option))]
    pub open_usd: Option<String>,
    pub physics_gpu: u32,
    #[builder(setter(into))]
    pub renderer: Renderer,
    pub samples_per_pixel_per_frame: u32,
    pub subdiv_refinement_level: u32,
    pub sync_loads: bool,
    pub width: u32,
    pub window_height: u32,
    pub window_width: u32,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            active_gpu: None,
            anti_aliasing: 3,
            denoiser: true,
            display_options: 3094,
            fast_shutdown: true,
            headless: true,
            height: 720,
            livesync_usd: None,
            max_bounces: 4,
            max_specular_transmission_bounces: 6,
            max_volume_bounces: 4,
            multi_gpu: true,
            open_usd: None,
            physics_gpu: 0,
            renderer: Renderer::default(),
            samples_per_pixel_per_frame: 64,
            subdiv_refinement_level: 0,
            sync_loads: true,
            width: 1280,
            window_height: 900,
            window_width: 1440,
        }
    }
}
