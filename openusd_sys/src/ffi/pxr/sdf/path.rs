use crate::{pxr, UsdError};
use cpp::cpp;

impl std::convert::TryFrom<&str> for pxr::SdfPath {
    type Error = UsdError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let value_str = std::ffi::CString::new(value).unwrap().into_raw() as *const _;
        Ok(unsafe {
            cpp!([value_str as "const char *"] -> pxr::SdfPath as "pxr::SdfPath" {
                return pxr::SdfPath(std::string(value_str));
            })
        })
    }
}

impl std::fmt::Display for pxr::SdfPath {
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
