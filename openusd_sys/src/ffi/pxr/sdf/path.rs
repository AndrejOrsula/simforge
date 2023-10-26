use crate::pxr;
use cpp::cpp;

impl std::convert::From<&str> for pxr::SdfPath {
    fn from(value: &str) -> Self {
        let value_str = std::ffi::CString::new(value).unwrap().into_raw() as *const _;
        unsafe {
            cpp!([value_str as "const char *"] -> pxr::SdfPath as "pxrInternal_v0_22__pxrReserved__::SdfPath" {
                return pxr::SdfPath(std::string(value_str));
            })
        }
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
