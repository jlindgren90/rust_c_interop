use std::ffi::{c_char, CStr, CString};

pub fn cstr(s: &str) -> CString {
    return CString::new(s).unwrap();
}

pub fn dyn_cstr(s: *const c_char) -> CString {
    unsafe {
        return CStr::from_ptr(s).to_owned();
    }
}
