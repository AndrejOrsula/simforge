use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/object_type_items.html#rna-enum-object-type-items>
#[derive(Debug, PartialEq)]
pub enum ObjectType {
    Mesh,
    Curve,
    Surface,
    Meta,
    Font,
    Curves,
    PointCloud,
    Volume,
    GreasePencil,
    Armature,
    Lattice,
    Empty,
    Light,
    LightProbe,
    Camera,
    Speaker,
}

impl Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ObjectType::Mesh => write!(f, "MESH"),
            ObjectType::Curve => write!(f, "CURVE"),
            ObjectType::Surface => write!(f, "SURFACE"),
            ObjectType::Meta => write!(f, "META"),
            ObjectType::Font => write!(f, "FONT"),
            ObjectType::Curves => write!(f, "CURVES"),
            ObjectType::PointCloud => write!(f, "POINTCLOUD"),
            ObjectType::Volume => write!(f, "VOLUME"),
            ObjectType::GreasePencil => write!(f, "GPENCIL"),
            ObjectType::Armature => write!(f, "ARMATURE"),
            ObjectType::Lattice => write!(f, "LATTICE"),
            ObjectType::Empty => write!(f, "EMPTY"),
            ObjectType::Light => write!(f, "LIGHT"),
            ObjectType::LightProbe => write!(f, "LIGHT_PROBE"),
            ObjectType::Camera => write!(f, "CAMERA"),
            ObjectType::Speaker => write!(f, "SPEAKER"),
        }
    }
}

impl From<&str> for ObjectType {
    fn from(s: &str) -> Self {
        match s {
            "MESH" => Self::Mesh,
            "CURVE" => Self::Curve,
            "SURFACE" => Self::Surface,
            "META" => Self::Meta,
            "FONT" => Self::Font,
            "CURVES" => Self::Curves,
            "POINTCLOUD" => Self::PointCloud,
            "VOLUME" => Self::Volume,
            "GPENCIL" => Self::GreasePencil,
            "ARMATURE" => Self::Armature,
            "LATTICE" => Self::Lattice,
            "EMPTY" => Self::Empty,
            "LIGHT" => Self::Light,
            "LIGHT_PROBE" => Self::LightProbe,
            "CAMERA" => Self::Camera,
            "SPEAKER" => Self::Speaker,
            _ => panic!("Unknown object type: {}", s),
        }
    }
}

impl pyo3::FromPyObject<'_> for ObjectType {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.into())
    }
}

impl pyo3::ToPyObject for ObjectType {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
