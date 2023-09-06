use crate::omni;
use cpp::cpp;
use openusd::pxr;

impl omni::usd::UsdContext {
    pub fn get_stage(&self) -> pxr::usd::Stage {
        unsafe {
            cpp!([self as "const omni::usd::UsdContext *"]
                -> pxr::usd::Stage as "const pxr::UsdStageRefPtr" {
                return self->getStage();
            })
        }
    }
}
