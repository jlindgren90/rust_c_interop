use std::ffi::{c_char, CString};
use std::sync::{LazyLock, RwLock};
use util::{cstr, dyn_cstr};

#[repr(C)]
#[allow(dead_code)]
pub enum CfgStrId {
    CfgFoo,
    CfgBar,
}
const NUM_STR_IDS: usize = CfgStrId::CfgBar as usize + 1;

#[repr(C)]
#[allow(dead_code)]
pub enum CfgIntId {
    CfgX,
    CfgY,
}
const NUM_INT_IDS: usize = CfgIntId::CfgY as usize + 1;

struct Cfg {
    strs: [CString; NUM_STR_IDS],
    ints: [i32; NUM_INT_IDS],
}

fn default_cfg() -> Cfg {
    Cfg {
        strs: std::array::from_fn(|_| cstr("")),
        ints: [0; NUM_INT_IDS],
    }
}

// All accesses to this RwLock should use try_read/write(). Since the
// app is single-threaded, the only reason for try_read/write() to fail
// is recursion, and in that case we want to panic rather than deadlock.
static CFG: LazyLock<RwLock<Cfg>> = LazyLock::new(|| RwLock::new(default_cfg()));

#[no_mangle]
pub extern "C" fn cfg_get_str(id: CfgStrId) -> *const c_char {
    CFG.try_read().unwrap().strs[id as usize].as_ptr()
}

#[no_mangle]
pub extern "C" fn cfg_set_str(id: CfgStrId, val: *const c_char) {
    CFG.try_write().unwrap().strs[id as usize] = dyn_cstr(val);
}

#[no_mangle]
pub extern "C" fn cfg_get_int(id: CfgIntId) -> i32 {
    CFG.try_read().unwrap().ints[id as usize]
}

#[no_mangle]
pub extern "C" fn cfg_set_int(id: CfgIntId, val: i32) {
    CFG.try_write().unwrap().ints[id as usize] = val;
}
