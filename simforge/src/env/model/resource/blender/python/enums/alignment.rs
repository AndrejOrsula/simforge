use std::fmt::{self, Display};

/// Wrapper around option for certain functions (unofficial)
#[derive(Debug, PartialEq)]
pub enum Alignment {
    World,
    View,
    Cursor,
}

impl Display for Alignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::World => write!(f, "WORLD"),
            Self::View => write!(f, "VIEW"),
            Self::Cursor => write!(f, "CURSOR"),
        }
    }
}

impl From<&str> for Alignment {
    fn from(s: &str) -> Self {
        match s {
            "WORLD" => Self::World,
            "VIEW" => Self::View,
            "CURSOR" => Self::Cursor,
            _ => panic!("Unknown object type: {}", s),
        }
    }
}

impl pyo3::ToPyObject for Alignment {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
