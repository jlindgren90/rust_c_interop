use lazy_static;
use std::collections::HashMap;
use std::ffi::{c_char, CString};
use std::sync::atomic::{AtomicU64, Ordering};
use util::dyn_cstr;

pub struct View {
    title: CString,
}

pub type ViewId = u64;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

lazy_static!(VIEWS, HashMap<ViewId, View>, HashMap::new(), views, views_mut);

#[no_mangle]
pub extern "C" fn view_new(title: *const c_char) -> ViewId {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    views_mut().insert(id, View {
        title: dyn_cstr(title),
    });
    return id;
}

#[no_mangle]
pub extern "C" fn view_get_title(id: ViewId) -> *const c_char {
    views().get(&id).unwrap().title.as_ptr()
}

#[no_mangle]
pub extern "C" fn view_set_title(id: ViewId, title: *const c_char) {
    views_mut().get_mut(&id).unwrap().title = dyn_cstr(title);
}

#[no_mangle]
pub extern "C" fn view_free(id: ViewId) {
    drop(views_mut().remove(&id).unwrap());
}
