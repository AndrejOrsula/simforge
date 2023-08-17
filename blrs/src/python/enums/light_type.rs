use std::fmt;

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/light_type_items.html#rna-enum-light-type-items>
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LightType {
    Area,
    Point,
    Spot,
    Sun,
}

impl From<&str> for LightType {
    fn from(s: &str) -> Self {
        match s {
            "AREA" => Self::Area,
            "POINT" => Self::Point,
            "SPOT" => Self::Spot,
            "SUN" => Self::Sun,
            _ => panic!("Invalid light type: {}", s),
        }
    }
}

impl fmt::Display for LightType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Area => write!(f, "AREA"),
            Self::Point => write!(f, "POINT"),
            Self::Spot => write!(f, "SPOT"),
            Self::Sun => write!(f, "SUN"),
        }
    }
}

impl pyo3::FromPyObject<'_> for LightType {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.into())
    }
}

impl pyo3::ToPyObject for LightType {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
