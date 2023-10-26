use crate::omni;
use cpp::cpp;
use openusd::pxr;

impl omni::usd::UsdContext {
    // pub fn get_stage(&self) -> pxr::UsdStageRefPtr {
    //     unsafe {
    //         cpp!([self as "const omni::usd::UsdContext *"]
    //             -> pxr::UsdStageRefPtr as "const pxrInternal_v0_22__pxrReserved__::UsdStageRefPtr" {
    //             return self->getStage();
    //         })
    //     }
    // }

    pub fn attach_stage(&self, stage_id: &pxr::UsdStageCache_Id) {
        unsafe {
            cpp!([self as "omni::usd::UsdContext *", stage_id as "const pxrInternal_v0_22__pxrReserved__::UsdStageCache::Id *"] {
                return self->attachStage(stage_id->ToLongInt(), [](bool result, const char* err) { std::cout << err;  return; });
            })
        }
    }
}
