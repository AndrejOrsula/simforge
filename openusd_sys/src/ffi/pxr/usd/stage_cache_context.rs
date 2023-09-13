use crate::pxr;
use cpp::{cpp, cpp_class};
use std::pin::Pin;

cpp_class!(
    pub unsafe struct UsdStageCacheContext as "pxr::UsdStageCacheContext"
);

crate::macros::impl_extern_type! {
    [Trivial]
    UsdStageCacheContext = "pxrInternal_v0_23::UsdStageCacheContext"
}

crate::macros::impl_vector_element!(
    [Trivial]
    "pxrInternal_v0_23$UsdStageCacheContext",
    "UsdStageCacheContext",
    UsdStageCacheContext
);

impl UsdStageCacheContext {
    pub fn new(cache: &pxr::UsdStageCache) -> Pin<Box<UsdStageCacheContext>> {
        let stage_cache_context = unsafe {
            cpp!([cache as "pxr::UsdStageCache *"] -> UsdStageCacheContext as "pxr::UsdStageCacheContext" {
                return pxr::UsdStageCacheContext(*cache);
            })
        };
        Box::into_pin(Box::new(stage_cache_context))
    }
}
