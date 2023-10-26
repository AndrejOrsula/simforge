use std::{
    ffi::{c_char, CStr, CString, NulError},
    mem::forget,
    slice::from_raw_parts,
    str::Utf8Error,
};

#[inline(always)]
pub fn to_cstring_array_raw(values: impl IntoIterator<Item = CString>) -> *mut *mut c_char {
    let mut values = values.into_iter().map(|s| s.into_raw()).collect::<Vec<_>>();
    let values_ptr = values.as_mut_ptr();
    forget(values);
    values_ptr
}

#[inline(always)]
pub fn to_cstring_array(
    values: impl IntoIterator<Item = String>,
) -> Result<*mut *mut c_char, NulError> {
    Ok(to_cstring_array_raw(
        values
            .into_iter()
            .map(|s| CString::new(s))
            .collect::<Result<Vec<_>, _>>()?,
    ))
}

// #[inline(always)]
// pub unsafe fn from_cstring_array_raw(data: *mut *mut c_char, count: usize) -> Vec<CString> {
//     from_raw_parts(data, count)
//         .iter()
//         .map(|s| CStr::from_ptr(*s).to_owned())
//         .collect()
// }

#[inline(always)]
pub unsafe fn from_cstring_array(
    data: *mut *mut c_char,
    count: usize,
) -> Result<Vec<String>, Utf8Error> {
    from_raw_parts(data, count)
        .iter()
        .map(|s| CStr::from_ptr(*s).to_str().map(|s| s.to_owned()))
        .collect()
}
