use crate::{pxr, UsdError};
use cpp::cpp;

impl std::cmp::PartialEq for pxr::TfToken {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            cpp!([self as "const pxr::TfToken *",
                  other as "const pxr::TfToken *"]
                    -> bool as "bool" {
                return (*self) == (*other);
            })
        }
    }
}

impl std::convert::TryFrom<&str> for pxr::TfToken {
    type Error = UsdError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let value_str = std::ffi::CString::new(value).unwrap().into_raw() as *const _;
        Ok(unsafe {
            cpp!([value_str as "const char *"] -> pxr::TfToken as "pxr::TfToken" {
                return pxr::TfToken(value_str);
            })
        })
    }
}

impl std::fmt::Display for pxr::TfToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = self.GetText();
        if text.is_null() {
            write!(f, "<invalid path>")
        } else {
            let text = unsafe { std::ffi::CStr::from_ptr(text) };
            write!(f, "{}", text.to_str().unwrap())
        }
    }
}
