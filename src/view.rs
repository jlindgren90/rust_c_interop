use std::collections::HashMap;
use std::ffi::{c_char, CString};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, RwLock};
use util::dyn_cstr;

pub struct View {
    title: CString,
}

pub type ViewId = u64;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

// All accesses to this RwLock should use try_read/write(). Since the
// app is single-threaded, the only reason for try_read/write() to fail
// is recursion, and in that case we want to panic rather than deadlock.
static VIEWS: LazyLock<RwLock<HashMap<ViewId, View>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

#[no_mangle]
pub extern "C" fn view_new(title: *const c_char) -> ViewId {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let view = View {
        title: dyn_cstr(title),
    };
    VIEWS.try_write().unwrap().insert(id, view);
    return id;
}

#[no_mangle]
pub extern "C" fn view_get_title(id: ViewId) -> *const c_char {
    let views = VIEWS.try_read().unwrap();
    views.get(&id).unwrap().title.as_ptr()
}

#[no_mangle]
pub extern "C" fn view_set_title(id: ViewId, title: *const c_char) {
    let mut views = VIEWS.try_write().unwrap();
    views.get_mut(&id).unwrap().title = dyn_cstr(title);
}

#[no_mangle]
pub extern "C" fn view_free(id: ViewId) {
    drop(VIEWS.try_write().unwrap().remove(&id).unwrap());
}
