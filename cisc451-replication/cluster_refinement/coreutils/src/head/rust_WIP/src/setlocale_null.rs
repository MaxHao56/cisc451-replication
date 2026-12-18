use ::libc;
extern "C" {
    fn setlocale_null_r_unlocked(
        category: libc::c_int,
        buf: *mut libc::c_char,
        bufsize: size_t,
    ) -> libc::c_int;
    fn setlocale_null_unlocked(category: libc::c_int) -> *const libc::c_char;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn setlocale_null_r(
    category: libc::c_int,
    buf: *mut libc::c_char,
    bufsize: usize,
) -> libc::c_int {
    unsafe { setlocale_null_r_unlocked(category, buf, bufsize.try_into().unwrap()) }
}
#[no_mangle]
pub fn setlocale_null(
    category: libc::c_int,
) -> *const libc::c_char {
    unsafe { setlocale_null_unlocked(category) }
}
