use crate::pxr;
use cpp::cpp;

impl pxr::UsdStageCache_Id {
    pub fn is_valid(&self) -> bool {
        unsafe {
            cpp!([self as "const pxr::UsdStageCache::Id *"] -> bool as "bool" {
                return self->IsValid();
            })
        }
    }
}

impl From<&pxr::UsdStageCache_Id> for i64 {
    fn from(value: &pxr::UsdStageCache_Id) -> Self {
        unsafe {
            cpp!([value as "const pxr::UsdStageCache::Id *"] -> i64 as "int64_t" {
                return value->ToLongInt();
            })
        }
    }
}
impl From<i64> for pxr::UsdStageCache_Id {
    fn from(value: i64) -> Self {
        unsafe {
            cpp!([value as "int64_t"] -> pxr::UsdStageCache_Id as "pxr::UsdStageCache::Id" {
                return pxr::UsdStageCache::Id::FromLongInt(value);
            })
        }
    }
}

impl From<&std::ffi::CStr> for pxr::UsdStageCache_Id {
    fn from(value: &std::ffi::CStr) -> Self {
        let value_ptr = value.as_ptr();
        unsafe {
            cpp!([value_ptr as "const char *"] -> pxr::UsdStageCache_Id as "pxr::UsdStageCache::Id" {
                return pxr::UsdStageCache::Id::FromString(std::string(value_ptr));
            })
        }
    }
}
impl From<pxr::UsdStageCache_Id> for std::ffi::CString {
    fn from(value: pxr::UsdStageCache_Id) -> Self {
        unsafe {
            std::ffi::CString::from_raw(
                cpp!([value as "pxr::UsdStageCache::Id"] -> *mut std::ffi::c_char as "const char *" {
                    return value.ToString().c_str();
                }),
            )
        }
    }
}
impl From<&pxr::UsdStageCache_Id> for std::ffi::CString {
    fn from(value: &pxr::UsdStageCache_Id) -> Self {
        unsafe {
            std::ffi::CString::from_raw(
                cpp!([value as "const pxr::UsdStageCache::Id *"] -> *mut std::ffi::c_char as "const char *" {
                    return value->ToString().c_str();
                }),
            )
        }
    }
}
impl AsRef<std::ffi::CStr> for pxr::UsdStageCache_Id {
    fn as_ref(&self) -> &std::ffi::CStr {
        unsafe {
            std::ffi::CStr::from_ptr(
                cpp!([self as "const pxr::UsdStageCache::Id *"] -> *const std::ffi::c_char as "const char *" {
                    return self->ToString().c_str();
                }),
            )
        }
    }
}
