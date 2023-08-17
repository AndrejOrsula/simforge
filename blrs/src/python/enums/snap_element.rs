use std::collections::HashSet;
use std::fmt;

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/snap_element_items.html#rna-enum-snap-element-items>
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapElement {
    Edge,
    EdgeMidpoint,
    EdgePerpendicular,
    Face,
    FaceNearest,
    Increment,
    Vertex,
    Volume,
}

impl fmt::Display for SnapElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapElement::Edge => write!(f, "EDGE"),
            SnapElement::EdgeMidpoint => write!(f, "EDGE_MIDPOINT"),
            SnapElement::EdgePerpendicular => write!(f, "EDGE_PERPENDICULAR"),
            SnapElement::Face => write!(f, "FACE"),
            SnapElement::FaceNearest => write!(f, "FACE_NEAREST"),
            SnapElement::Increment => write!(f, "INCREMENT"),
            SnapElement::Vertex => write!(f, "VERTEX"),
            SnapElement::Volume => write!(f, "VOLUME"),
        }
    }
}

impl From<&str> for SnapElement {
    fn from(s: &str) -> Self {
        match s {
            "EDGE_MIDPOINT" => Self::EdgeMidpoint,
            "EDGE_PERPENDICULAR" => Self::EdgePerpendicular,
            "EDGE" => Self::Edge,
            "FACE_NEAREST" => Self::FaceNearest,
            "FACE" => Self::Face,
            "INCREMENT" => Self::Increment,
            "VERTEX" => Self::Vertex,
            "VOLUME" => Self::Volume,
            _ => panic!("Unknown snap element: {}", s),
        }
    }
}

impl pyo3::ToPyObject for SnapElement {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        let mut hashset = HashSet::new();
        hashset.insert(self.to_string());
        hashset.to_object(py)
    }
}
