use lazy_static;
use std::ffi::{c_char, CString};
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

lazy_static!(CFG, Cfg, default_cfg(), cfg, cfg_mut);

#[no_mangle]
pub extern "C" fn cfg_get_str(id: CfgStrId) -> *const c_char {
    cfg().strs[id as usize].as_ptr()
}

#[no_mangle]
pub extern "C" fn cfg_set_str(id: CfgStrId, val: *const c_char) {
    cfg_mut().strs[id as usize] = dyn_cstr(val);
}

#[no_mangle]
pub extern "C" fn cfg_get_int(id: CfgIntId) -> i32 {
    cfg().ints[id as usize]
}

#[no_mangle]
pub extern "C" fn cfg_set_int(id: CfgIntId, val: i32) {
    cfg_mut().ints[id as usize] = val;
}
