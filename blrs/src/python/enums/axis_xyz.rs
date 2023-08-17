use std::fmt;

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/axis_xyz_items.html#rna-enum-axis-xyz-items>
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AxisXYZ {
    X,
    Y,
    Z,
}

impl From<&str> for AxisXYZ {
    fn from(s: &str) -> Self {
        match s {
            "X" => Self::X,
            "Y" => Self::Y,
            "Z" => Self::Z,
            _ => panic!("Invalid axis: {}", s),
        }
    }
}

impl fmt::Display for AxisXYZ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::X => write!(f, "X"),
            Self::Y => write!(f, "Y"),
            Self::Z => write!(f, "Z"),
        }
    }
}

impl pyo3::ToPyObject for AxisXYZ {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
