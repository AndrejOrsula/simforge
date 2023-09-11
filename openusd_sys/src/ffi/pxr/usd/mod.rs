pub mod attribute;
// pub mod attribute_vector;
// pub mod common;
pub mod prim;
pub mod prim_range;
// pub mod references;
// pub mod relationship;
pub mod stage;
pub mod stage_cache;
// pub mod time_code;

use crate::pxr;

crate::macros::impl_vector_element!(
    opaque,
    "pxrInternal_v0_23$UsdProperty",
    "UsdProperty",
    pxr::UsdProperty
);

crate::macros::impl_vector_element!(
    opaque,
    "pxrInternal_v0_23$UsdRelationship",
    "UsdRelationship",
    pxr::UsdRelationship
);
