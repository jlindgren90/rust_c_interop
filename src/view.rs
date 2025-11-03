include!("../build/view_impl.rs");

use lazy_static;
use std::collections::HashMap;
use std::ffi::{c_char, CString};
use std::sync::atomic::{AtomicPtr, AtomicU64, Ordering};
use util::{cstr, dyn_cstr};

pub struct View {
    impl_: AtomicPtr<view_impl>,
    title: CString,
}

pub type ViewId = u64;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

lazy_static!(VIEWS, HashMap<ViewId, View>, HashMap::new(), views, views_mut);

#[no_mangle]
pub extern "C" fn view_new(impl_: *mut view_impl) -> ViewId {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let view = View {
        impl_: impl_.into(),
        title: cstr(""),
    };
    views_mut().insert(id, view);
    return id;
}

#[no_mangle]
pub extern "C" fn view_get_title(id: ViewId) -> *const c_char {
    static EMPTY: c_char = 0;
    match views().get(&id) {
        Some(view) => view.title.as_ptr(),
        None => &EMPTY,
    }
}

#[no_mangle]
pub extern "C" fn view_set_title(id: ViewId, title: *const c_char) {
    if let Some(view) = views_mut().get_mut(&id) {
        view.title = dyn_cstr(title);
        let impl_ = view.impl_.load(Ordering::Relaxed);
        unsafe {
            view_impl_set_title(impl_, title);
        }
    }
}

#[no_mangle]
pub extern "C" fn view_free(id: ViewId) {
    views_mut().remove(&id);
}
