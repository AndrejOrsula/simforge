use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderVariant {
    Preview,
    Render,
}

impl From<&str> for RenderVariant {
    fn from(s: &str) -> Self {
        match s {
            "PREVIEW" => Self::Preview,
            "RENDER" => Self::Render,
            _ => panic!("Unknown render variant: {}", s),
        }
    }
}

impl fmt::Display for RenderVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Preview => write!(f, "PREVIEW"),
            Self::Render => write!(f, "RENDER"),
        }
    }
}

impl pyo3::ToPyObject for RenderVariant {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
