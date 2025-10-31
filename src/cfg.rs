use std::ffi::{c_char, CStr, CString};
use std::sync::{LazyLock, RwLock};

fn cstr(s: &str) -> CString {
    return CString::new(s).unwrap();
}

fn dyn_cstr(s: *const c_char) -> CString {
    unsafe {
        return CStr::from_ptr(s).to_owned();
    }
}

struct Cfg {
    foo: CString,
    bar: CString,
    x: i32,
    y: i32,
}

fn default_cfg() -> Cfg {
    Cfg {
        foo: cstr(""),
        bar: cstr(""),
        x: 0,
        y: 0,
    }
}

// All accesses to this RwLock should use try_read/write(). Since the
// app is single-threaded, the only reason for try_read/write() to fail
// is recursion, and in that case we want to panic rather than deadlock.
static CFG: LazyLock<RwLock<Cfg>> = LazyLock::new(|| RwLock::new(default_cfg()));

macro_rules! cfg_get_str {
    ($key:ident) => {{
        CFG.try_read().unwrap().$key.as_ptr()
    }};
}

macro_rules! cfg_set_str {
    ($key:ident, $val:expr) => {{
        CFG.try_write().unwrap().$key = dyn_cstr($val);
    }};
}

macro_rules! cfg_get_val {
    ($key:ident) => {{
        CFG.try_read().unwrap().$key
    }};
}

macro_rules! cfg_set_val {
    ($key:ident, $val:expr) => {{
        CFG.try_write().unwrap().$key = $val;
    }};
}

#[no_mangle]
pub extern "C" fn cfg_get_foo() -> *const c_char {
    return cfg_get_str!(foo);
}

#[no_mangle]
pub extern "C" fn cfg_set_foo(val: *const c_char) {
    cfg_set_str!(foo, val);
}

#[no_mangle]
pub extern "C" fn cfg_get_bar() -> *const c_char {
    return cfg_get_str!(bar);
}

#[no_mangle]
pub extern "C" fn cfg_set_bar(val: *const c_char) {
    cfg_set_str!(bar, val);
}

#[no_mangle]
pub extern "C" fn cfg_get_x() -> i32 {
    return cfg_get_val!(x);
}

#[no_mangle]
pub extern "C" fn cfg_set_x(val: i32) {
    cfg_set_val!(x, val);
}

#[no_mangle]
pub extern "C" fn cfg_get_y() -> i32 {
    return cfg_get_val!(y);
}

#[no_mangle]
pub extern "C" fn cfg_set_y(val: i32) {
    cfg_set_val!(y, val);
}
