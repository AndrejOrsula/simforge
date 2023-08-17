use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OriginCenter {
    Bounds,
    Median,
}

impl From<&str> for OriginCenter {
    fn from(s: &str) -> Self {
        match s {
            "BOUNDS" => Self::Bounds,
            "MEDIAN" => Self::Median,
            _ => panic!("Unknown origin center: {}", s),
        }
    }
}

impl fmt::Display for OriginCenter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bounds => write!(f, "BOUNDS"),
            Self::Median => write!(f, "MEDIAN"),
        }
    }
}
impl pyo3::ToPyObject for OriginCenter {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
