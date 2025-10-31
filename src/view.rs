use std::ffi::{c_char, CString};
use util::dyn_cstr;

pub struct View {
    title: CString,
}

#[no_mangle]
pub extern "C" fn view_new(title: *const c_char) -> *mut View {
    Box::into_raw(Box::new(View {
        title: dyn_cstr(title),
    }))
}

#[no_mangle]
pub extern "C" fn view_get_title(view: *const View) -> *const c_char {
    unsafe { (*view).title.as_ptr() }
}

#[no_mangle]
pub extern "C" fn view_set_title(view: *mut View, title: *const c_char) {
    unsafe {
        (*view).title = dyn_cstr(title);
    }
}

#[no_mangle]
pub extern "C" fn view_free(view: *mut View) {
    unsafe {
        drop(Box::from_raw(view));
    }
}
