use std::fmt;

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/mesh_select_mode_items.html#rna-enum-mesh-select-mode-items>
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeshSelectMode {
    Edge,
    Face,
    Vert,
}

impl From<&str> for MeshSelectMode {
    fn from(s: &str) -> Self {
        match s {
            "EDGE" => Self::Edge,
            "FACE" => Self::Face,
            "VERT" => Self::Vert,
            _ => panic!("Invalid mesh selection mode: {}", s),
        }
    }
}

impl fmt::Display for MeshSelectMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Edge => write!(f, "EDGE"),
            Self::Face => write!(f, "FACE"),
            Self::Vert => write!(f, "VERT"),
        }
    }
}

impl pyo3::ToPyObject for MeshSelectMode {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
