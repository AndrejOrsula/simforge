use std::fmt::{self, Display};

/// Wrapper around option for certain functions (unofficial)
#[derive(Debug, PartialEq)]
pub enum RenderVariant {
    Preview,
    Render,
}

impl Display for RenderVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Preview => write!(f, "PREVIEW"),
            Self::Render => write!(f, "RENDER"),
        }
    }
}

impl From<&str> for RenderVariant {
    fn from(s: &str) -> Self {
        match s {
            "PREVIEW" => Self::Preview,
            "RENDER" => Self::Render,
            _ => panic!("Unknown object type: {}", s),
        }
    }
}

impl pyo3::ToPyObject for RenderVariant {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
