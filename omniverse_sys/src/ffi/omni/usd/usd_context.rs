use crate::omni;
use cpp::cpp;
use openusd::pxr;

impl omni::usd::UsdContext {
    // pub fn get_stage(&self) -> pxr::UsdStageRefPtr {
    //     unsafe {
    //         cpp!([self as "const omni::usd::UsdContext *"]
    //             -> pxr::UsdStageRefPtr as "const pxr::UsdStageRefPtr" {
    //             return self->getStage();
    //         })
    //     }
    // }
}
