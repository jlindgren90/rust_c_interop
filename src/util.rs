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
    ($name:ident, $type:ty, $default_val:expr, $read:ident, $write:ident) => {
        static $name: std::sync::LazyLock<std::sync::RwLock<$type>> =
            std::sync::LazyLock::new(|| std::sync::RwLock::new($default_val));

        fn $read() -> std::sync::RwLockReadGuard<'static, $type> {
            // This is intended for single-threaded code. Using try_read()
            // so that we panic instead of deadlock in case of recursion.
            $name
                .try_read()
                .expect(&format!("invalid access to {}", stringify!($name)))
        }

        fn $write() -> std::sync::RwLockWriteGuard<'static, $type> {
            // This is intended for single-threaded code. Using try_write()
            // so that we panic instead of deadlock in case of recursion.
            $name
                .try_write()
                .expect(&format!("invalid access to {}", stringify!($name)))
        }
    };
}
