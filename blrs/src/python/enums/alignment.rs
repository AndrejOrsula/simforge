use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alignment {
    Cursor,
    View,
    World,
}

impl From<&str> for Alignment {
    fn from(s: &str) -> Self {
        match s {
            "CURSOR" => Self::Cursor,
            "VIEW" => Self::View,
            "WORLD" => Self::World,
            _ => panic!("Unknown alignment: {}", s),
        }
    }
}

impl fmt::Display for Alignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cursor => write!(f, "CURSOR"),
            Self::View => write!(f, "VIEW"),
            Self::World => write!(f, "WORLD"),
        }
    }
}

impl pyo3::ToPyObject for Alignment {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
