use crate::pxr;
use cpp::cpp;
use std::pin::Pin;

impl pxr::UsdUtilsStageCache {
    pub fn get() -> Pin<Box<pxr::UsdStageCache>> {
        let stage_cache = unsafe {
            cpp!([]
                -> pxr::UsdStageCache as "pxrInternal_v0_22__pxrReserved__::UsdStageCache" {
                return pxr::UsdUtilsStageCache::Get();
            })
        };
        Box::into_pin(Box::new(stage_cache))
    }
}
