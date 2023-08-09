use std::collections::HashSet;
use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/snap_element_items.html#rna-enum-snap-element-items>
#[derive(Debug, PartialEq)]
pub enum SnapElement {
    Increment,
    Vertex,
    Edge,
    Face,
    FaceNearest,
    Volume,
    EdgeMidpoint,
    EdgePerpendicular,
}

impl Display for SnapElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapElement::Increment => write!(f, "INCREMENT"),
            SnapElement::Vertex => write!(f, "VERTEX"),
            SnapElement::Edge => write!(f, "EDGE"),
            SnapElement::Face => write!(f, "FACE"),
            SnapElement::FaceNearest => write!(f, "FACE_NEAREST"),
            SnapElement::Volume => write!(f, "VOLUME"),
            SnapElement::EdgeMidpoint => write!(f, "EDGE_MIDPOINT"),
            SnapElement::EdgePerpendicular => write!(f, "EDGE_PERPENDICULAR"),
        }
    }
}

impl From<&str> for SnapElement {
    fn from(s: &str) -> Self {
        match s {
            "INCREMENT" => Self::Increment,
            "VERTEX" => Self::Vertex,
            "EDGE" => Self::Edge,
            "FACE" => Self::Face,
            "FACE_NEAREST" => Self::FaceNearest,
            "VOLUME" => Self::Volume,
            "EDGE_MIDPOINT" => Self::EdgeMidpoint,
            "EDGE_PERPENDICULAR" => Self::EdgePerpendicular,
            _ => panic!("Unknown object type: {}", s),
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
