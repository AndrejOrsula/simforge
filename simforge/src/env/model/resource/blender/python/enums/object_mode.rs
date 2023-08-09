use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/object_mode_items.html#rna-enum-object-mode-items>
#[derive(Debug, PartialEq)]
pub enum ObjectMode {
    Object,
    Edit,
    Pose,
    Sculpt,
    VertexPaint,
    WeightPaint,
    TexturePaint,
    ParticleEdit,
    EditGpencil,
    SculptGpencil,
    PaintGpencil,
    WeightGpencil,
    VertexGpencil,
    SculptCurves,
}

impl Display for ObjectMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ObjectMode::Object => write!(f, "OBJECT"),
            ObjectMode::Edit => write!(f, "EDIT"),
            ObjectMode::Pose => write!(f, "POSE"),
            ObjectMode::Sculpt => write!(f, "SCULPT"),
            ObjectMode::VertexPaint => write!(f, "VERTEX_PAINT"),
            ObjectMode::WeightPaint => write!(f, "WEIGHT_PAINT"),
            ObjectMode::TexturePaint => write!(f, "TEXTURE_PAINT"),
            ObjectMode::ParticleEdit => write!(f, "PARTICLE_EDIT"),
            ObjectMode::EditGpencil => write!(f, "EDIT_GPENCIL"),
            ObjectMode::SculptGpencil => write!(f, "SCULPT_GPENCIL"),
            ObjectMode::PaintGpencil => write!(f, "PAINT_GPENCIL"),
            ObjectMode::WeightGpencil => write!(f, "WEIGHT_GPENCIL"),
            ObjectMode::VertexGpencil => write!(f, "VERTEX_GPENCIL"),
            ObjectMode::SculptCurves => write!(f, "SCULPT_CURVES"),
        }
    }
}

impl From<&str> for ObjectMode {
    fn from(s: &str) -> Self {
        match s {
            "OBJECT" => Self::Object,
            "EDIT" => Self::Edit,
            "POSE" => Self::Pose,
            "SCULPT" => Self::Sculpt,
            "VERTEX_PAINT" => Self::VertexPaint,
            "WEIGHT_PAINT" => Self::WeightPaint,
            "TEXTURE_PAINT" => Self::TexturePaint,
            "PARTICLE_EDIT" => Self::ParticleEdit,
            "EDIT_GPENCIL" => Self::EditGpencil,
            "SCULPT_GPENCIL" => Self::SculptGpencil,
            "PAINT_GPENCIL" => Self::PaintGpencil,
            "WEIGHT_GPENCIL" => Self::WeightGpencil,
            "VERTEX_GPENCIL" => Self::VertexGpencil,
            "SCULPT_CURVES" => Self::SculptCurves,
            _ => panic!("Unknown context mode: {}", s),
        }
    }
}

impl pyo3::FromPyObject<'_> for ObjectMode {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.into())
    }
}

impl pyo3::ToPyObject for ObjectMode {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
