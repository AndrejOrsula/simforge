use super::Stage;
use crate::pxr;
use cpp::*;

cpp! {{
    #pragma GCC diagnostic push
    #pragma GCC diagnostic ignored "-Wunused-parameter"
    #pragma GCC diagnostic ignored "-Wmissing-field-initializers"
    #include "openusd_sys/pxr.h"
    #pragma GCC diagnostic pop
}}

cpp_class!(
    /// https://openusd.org/release/api/class_usd_stage_cache.html#details
    pub unsafe struct StageCache as "pxr::UsdStageCache"
);

impl StageCache {
    pub fn utils_get() -> pxr::Result<Self> {
        UtilsStageCache::get()
    }

    pub fn new() -> pxr::Result<Self> {
        Ok(unsafe {
            cpp!([]
                -> StageCache as "pxr::UsdStageCache" {
                return pxr::UsdStageCache();
            })
        })
    }

    pub fn clear(&mut self) -> pxr::Result<()> {
        Ok(unsafe {
            cpp!([self as "pxr::UsdStageCache *"] {
                self->Clear();
            })
        })
    }

    pub fn contains_stage(&self, stage: &Stage) -> pxr::Result<bool> {
        Ok(unsafe {
            cpp!([self as "const pxr::UsdStageCache *", stage as "const pxr::UsdStageRefPtr *"]
                -> bool as "bool" {
                return self->Contains(*stage);
            })
        })
    }

    pub fn contains_id(&self, _id: Option<()>) -> pxr::Result<bool> {
        todo!()
    }

    pub fn get_all_stages(&self) -> pxr::Result<Vec<Stage>> {
        Ok(unsafe {
            cpp!([self as "const pxr::UsdStageCache *"]
                -> Vec<Stage> as "std::vector<pxr::UsdStageRefPtr>" {
                return self->GetAllStages();
            })
        })
    }
}

cpp_class!(
    /// https://openusd.org/release/api/class_usd_utils_stage_cache.html#details
    unsafe struct UtilsStageCache as "pxr::UsdUtilsStageCache"
);

impl UtilsStageCache {
    fn get() -> pxr::Result<StageCache> {
        Ok(unsafe {
            cpp!([]
                -> StageCache as "pxr::UsdStageCache" {
                return pxr::UsdUtilsStageCache::Get();
            })
        })
    }
}
