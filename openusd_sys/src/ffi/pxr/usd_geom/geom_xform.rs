use crate::pxr;
use cpp::cpp;
use std::pin::Pin;

crate::macros::impl_vector_element!(
    [Opaque]
    "pxrInternal_v0_22__pxrReserved__$UsdGeomXformOp",
    "UsdGeomXformOp",
    pxr::UsdGeomXformOp
);

impl pxr::UsdGeomXformOp {
    pub fn set_vec3f(self: Pin<&mut Self>, value: &pxr::GfVec3f) -> bool {
        unsafe {
            cpp!([self as "pxrInternal_v0_22__pxrReserved__::UsdGeomXformOp *", value as "const pxrInternal_v0_22__pxrReserved__::GfVec3f *"] -> bool as "bool" {
                return self->Set(*value);
            })
        }
    }
}
