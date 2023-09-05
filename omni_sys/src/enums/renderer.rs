use crate::{result::Result, OmniError};
use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    PathTracing,
    RayTracedLighting,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::RayTracedLighting
    }
}

impl TryFrom<&str> for Renderer {
    type Error = OmniError;

    fn try_from(s: &str) -> Result<Self> {
        Ok(match s {
            "PathTracing" => Self::PathTracing,
            "RayTracedLighting" => Self::RayTracedLighting,
            _ => Err(OmniError::ValueError(format!("Unknown renderer: {}", s)))?,
        })
    }
}

impl fmt::Display for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PathTracing => write!(f, "PathTracing"),
            Self::RayTracedLighting => write!(f, "RayTracedLighting"),
        }
    }
}
