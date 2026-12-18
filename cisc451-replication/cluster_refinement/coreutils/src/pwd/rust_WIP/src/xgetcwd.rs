use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn getcwd(__buf: *mut libc::c_char, __size: size_t) -> *mut libc::c_char;
    fn xalloc_die();
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn xgetcwd() -> *mut libc::c_char {
    let cwd = unsafe {
        let ptr = libc::getcwd(std::ptr::null_mut(), 0);
        if ptr.is_null() && *libc::__errno_location() == libc::ENOMEM as libc::c_int {
            xalloc_die();
        }
        ptr
    };
    cwd
}
