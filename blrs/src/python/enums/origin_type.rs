use std::fmt;

/// Wrapper around option for certain functions (unofficial)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OriginType {
    GeometryOrigin,
    OriginCenterOfMass,
    OriginCenterOfVolume,
    OriginCursor,
    OriginGeometry,
}

impl From<&str> for OriginType {
    fn from(s: &str) -> Self {
        match s {
            "GEOMETRY_ORIGIN" => Self::GeometryOrigin,
            "ORIGIN_CENTER_OF_MASS" => Self::OriginCenterOfMass,
            "ORIGIN_CENTER_OF_VOLUME" => Self::OriginCenterOfVolume,
            "ORIGIN_CURSOR" => Self::OriginCursor,
            "ORIGIN_GEOMETRY" => Self::OriginGeometry,
            _ => panic!("Unknown origin type: {}", s),
        }
    }
}

impl fmt::Display for OriginType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GeometryOrigin => write!(f, "GEOMETRY_ORIGIN"),
            Self::OriginCenterOfMass => write!(f, "ORIGIN_CENTER_OF_MASS"),
            Self::OriginCenterOfVolume => write!(f, "ORIGIN_CENTER_OF_VOLUME"),
            Self::OriginCursor => write!(f, "ORIGIN_CURSOR"),
            Self::OriginGeometry => write!(f, "ORIGIN_GEOMETRY"),
        }
    }
}

impl pyo3::ToPyObject for OriginType {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
