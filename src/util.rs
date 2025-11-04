use std::ffi::{c_char, CStr, CString};

pub fn cstr(s: &str) -> CString {
    return CString::new(s).expect("invalid string");
}

pub fn dyn_cstr(s: *const c_char) -> CString {
    if s.is_null() {
        return cstr("");
    }
    unsafe {
        return CStr::from_ptr(s).to_owned();
    }
}

#[macro_export]
macro_rules! lazy_static {
    ($name:ident, $type:ty, $init:expr, $read:ident, $write:ident) => {
        static mut $name: Option<std::cell::RefCell<$type>> = None;

        fn $read() -> std::cell::Ref<'static, $type> {
            // SAFETY: single-threaded
            unsafe {
                #[allow(static_mut_refs)]
                $name.get_or_insert_with(|| $init.into()).borrow()
            }
        }

        fn $write() -> std::cell::RefMut<'static, $type> {
            // SAFETY: single-threaded
            unsafe {
                #[allow(static_mut_refs)]
                $name.get_or_insert_with(|| $init.into()).borrow_mut()
            }
        }
    };
}
