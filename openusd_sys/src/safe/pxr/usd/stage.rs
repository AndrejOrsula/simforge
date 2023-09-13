/// Conversions between `pxr::UsdStageWeakPtr` and `pxr::UsdStageWeakPtr_AutocxxConcrete` (exactly the same type)
mod autocxx_conversions {
    use crate::pxr;

    impl From<pxr::UsdStageWeakPtr> for pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: pxr::UsdStageWeakPtr) -> Self {
            unsafe { *std::mem::transmute::<_, Box<Self>>(Box::new(value)) }
        }
    }

    impl From<pxr::UsdStageWeakPtr_AutocxxConcrete> for pxr::UsdStageWeakPtr {
        fn from(value: pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { *std::mem::transmute::<_, Box<Self>>(Box::new(value)) }
        }
    }

    impl From<&pxr::UsdStageWeakPtr> for &pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr> for &mut pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &mut pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr> for &pxr::UsdStageWeakPtr_AutocxxConcrete {
        fn from(value: &mut pxr::UsdStageWeakPtr) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&pxr::UsdStageWeakPtr_AutocxxConcrete> for &pxr::UsdStageWeakPtr {
        fn from(value: &pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr_AutocxxConcrete> for &mut pxr::UsdStageWeakPtr {
        fn from(value: &mut pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }

    impl From<&mut pxr::UsdStageWeakPtr_AutocxxConcrete> for &pxr::UsdStageWeakPtr {
        fn from(value: &mut pxr::UsdStageWeakPtr_AutocxxConcrete) -> Self {
            unsafe { std::mem::transmute(value) }
        }
    }
}
