use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextOverflow {
    None,
    Scale,
    Truncate,
}

impl From<&str> for TextOverflow {
    fn from(s: &str) -> Self {
        match s {
            "NONE" => Self::None,
            "SCALE" => Self::Scale,
            "TRUNCATE" => Self::Truncate,
            _ => panic!("Unknown text overflow: {}", s),
        }
    }
}

impl fmt::Display for TextOverflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "NONE"),
            Self::Scale => write!(f, "SCALE"),
            Self::Truncate => write!(f, "TRUNCATE"),
        }
    }
}

impl pyo3::FromPyObject<'_> for TextOverflow {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.into())
    }
}

impl pyo3::ToPyObject for TextOverflow {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
