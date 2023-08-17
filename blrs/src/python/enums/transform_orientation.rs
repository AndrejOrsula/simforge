use std::fmt;

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/transform_orientation_items.html#rna-enum-transform-orientation-items>
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransformOrientation {
    Cursor,
    Gimbal,
    Global,
    Local,
    Normal,
    Parent,
    View,
}

impl From<&str> for TransformOrientation {
    fn from(s: &str) -> Self {
        match s {
            "CURSOR" => Self::Cursor,
            "GIMBAL" => Self::Gimbal,
            "GLOBAL" => Self::Global,
            "LOCAL" => Self::Local,
            "NORMAL" => Self::Normal,
            "PARENT" => Self::Parent,
            "VIEW" => Self::View,
            _ => panic!("Unknown transform orientation: {}", s),
        }
    }
}

impl fmt::Display for TransformOrientation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cursor => write!(f, "CURSOR"),
            Self::Gimbal => write!(f, "GIMBAL"),
            Self::Global => write!(f, "GLOBAL"),
            Self::Local => write!(f, "LOCAL"),
            Self::Normal => write!(f, "NORMAL"),
            Self::Parent => write!(f, "PARENT"),
            Self::View => write!(f, "VIEW"),
        }
    }
}

impl pyo3::ToPyObject for TransformOrientation {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
