use std;

use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn getcwd(__buf: *mut libc::c_char, __size: size_t) -> *mut libc::c_char;
    fn xalloc_die();
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn xgetcwd() -> Option<std::ffi::CString> {
    unsafe {
        let cwd = libc::getcwd(std::ptr::null_mut(), 0);
        if cwd.is_null() {
            if *libc::__errno_location() == libc::ENOMEM {
                xalloc_die();
            }
            None
        } else {
            let c_str = std::ffi::CString::from_raw(cwd);
            Some(c_str)
        }
    }
}

