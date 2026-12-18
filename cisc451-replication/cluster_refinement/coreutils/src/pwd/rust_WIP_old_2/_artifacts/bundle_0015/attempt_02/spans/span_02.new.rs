pub fn setlocale_null_r(
    category: libc::c_int,
    buf: *mut libc::c_char,
    bufsize: size_t,
) -> libc::c_int {
    unsafe { setlocale_null_r_unlocked(category, buf, bufsize) }
}