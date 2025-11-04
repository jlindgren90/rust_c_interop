include!("../build/view_impl.rs");

use lazy_static;
use std::collections::HashMap;
use std::ffi::{c_char, CString};
use util::cstring;

pub struct View {
    impl_: *mut view_impl,
    title: CString,
}

pub type ViewId = u64;

#[derive(Default)]
pub struct Views {
    by_id: HashMap<ViewId, View>,
    max_id: ViewId,
}

lazy_static!(VIEWS, Views, Views::default(), views, views_mut);

#[no_mangle]
pub extern "C" fn view_new(impl_: *mut view_impl) -> ViewId {
    let mut views = views_mut();
    views.max_id += 1;
    let id = views.max_id;
    let view = View {
        impl_: impl_,
        title: CString::default(),
    };
    views.by_id.insert(id, view);
    return id;
}

#[no_mangle]
pub extern "C" fn view_get_title(id: ViewId) -> *const c_char {
    static EMPTY: c_char = 0;
    match views().by_id.get(&id) {
        Some(view) => view.title.as_ptr(),
        None => &EMPTY,
    }
}

#[no_mangle]
pub extern "C" fn view_set_title(id: ViewId, title: *const c_char) {
    if let Some(view) = views_mut().by_id.get_mut(&id) {
        view.title = cstring(title);
        unsafe {
            view_impl_set_title(view.impl_, title);
        }
    }
}

#[no_mangle]
pub extern "C" fn view_free(id: ViewId) {
    views_mut().by_id.remove(&id);
}
