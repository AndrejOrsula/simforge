use crate::{result::Result, IsaacSimError};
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
    type Error = IsaacSimError;

    fn try_from(s: &str) -> Result<Self> {
        Ok(match s {
            "PathTracing" => Self::PathTracing,
            "RayTracedLighting" => Self::RayTracedLighting,
            _ => Err(IsaacSimError::ValueError(format!(
                "Unknown renderer: {}",
                s
            )))?,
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

impl pyo3::FromPyObject<'_> for Renderer {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.try_into()?)
    }
}

impl pyo3::ToPyObject for Renderer {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
