use std::fmt::{self, Display};

/// Wrapper around <https://docs.blender.org/api/latest/bpy_types_enum_items/context_mode_items.html>
#[derive(Debug, PartialEq)]
pub enum ContextMode {
    EditMesh,
    EditCurve,
    EditCurves,
    EditSurface,
    EditText,
    EditArmature,
    EditMetaball,
    EditLattice,
    Pose,
    Sculpt,
    PaintWeight,
    PaintVertex,
    PaintTexture,
    Particle,
    Object,
    PaintGpencil,
    EditGpencil,
    SculptGpencil,
    WeightGpencil,
    VertexGpencil,
    SculptCurves,
}

impl Display for ContextMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContextMode::EditMesh => write!(f, "EDIT_MESH"),
            ContextMode::EditCurve => write!(f, "EDIT_CURVE"),
            ContextMode::EditCurves => write!(f, "EDIT_CURVES"),
            ContextMode::EditSurface => write!(f, "EDIT_SURFACE"),
            ContextMode::EditText => write!(f, "EDIT_TEXT"),
            ContextMode::EditArmature => write!(f, "EDIT_ARMATURE"),
            ContextMode::EditMetaball => write!(f, "EDIT_METABALL"),
            ContextMode::EditLattice => write!(f, "EDIT_LATTICE"),
            ContextMode::Pose => write!(f, "POSE"),
            ContextMode::Sculpt => write!(f, "SCULPT"),
            ContextMode::PaintWeight => write!(f, "PAINT_WEIGHT"),
            ContextMode::PaintVertex => write!(f, "PAINT_VERTEX"),
            ContextMode::PaintTexture => write!(f, "PAINT_TEXTURE"),
            ContextMode::Particle => write!(f, "PARTICLE"),
            ContextMode::Object => write!(f, "OBJECT"),
            ContextMode::PaintGpencil => write!(f, "PAINT_GPENCIL"),
            ContextMode::EditGpencil => write!(f, "EDIT_GPENCIL"),
            ContextMode::SculptGpencil => write!(f, "SCULPT_GPENCIL"),
            ContextMode::WeightGpencil => write!(f, "WEIGHT_GPENCIL"),
            ContextMode::VertexGpencil => write!(f, "VERTEX_GPENCIL"),
            ContextMode::SculptCurves => write!(f, "SCULPT_CURVES"),
        }
    }
}

impl From<&str> for ContextMode {
    fn from(s: &str) -> Self {
        match s {
            "EDIT_MESH" => Self::EditMesh,
            "EDIT_CURVE" => Self::EditCurve,
            "EDIT_CURVES" => Self::EditCurves,
            "EDIT_SURFACE" => Self::EditSurface,
            "EDIT_TEXT" => Self::EditText,
            "EDIT_ARMATURE" => Self::EditArmature,
            "EDIT_METABALL" => Self::EditMetaball,
            "EDIT_LATTICE" => Self::EditLattice,
            "POSE" => Self::Pose,
            "SCULPT" => Self::Sculpt,
            "PAINT_WEIGHT" => Self::PaintWeight,
            "PAINT_VERTEX" => Self::PaintVertex,
            "PAINT_TEXTURE" => Self::PaintTexture,
            "PARTICLE" => Self::Particle,
            "OBJECT" => Self::Object,
            "PAINT_GPENCIL" => Self::PaintGpencil,
            "EDIT_GPENCIL" => Self::EditGpencil,
            "SCULPT_GPENCIL" => Self::SculptGpencil,
            "WEIGHT_GPENCIL" => Self::WeightGpencil,
            "VERTEX_GPENCIL" => Self::VertexGpencil,
            "SCULPT_CURVES" => Self::SculptCurves,
            _ => panic!("Unknown context mode: {}", s),
        }
    }
}

impl pyo3::FromPyObject<'_> for ContextMode {
    fn extract(value: &pyo3::PyAny) -> pyo3::PyResult<Self> {
        Ok(value.str()?.to_str()?.into())
    }
}

impl pyo3::ToPyObject for ContextMode {
    fn to_object(&self, py: pyo3::Python<'_>) -> pyo3::PyObject {
        self.to_string().to_object(py)
    }
}
