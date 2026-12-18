pub unsafe extern "C" fn setlocale_null_r(
    category: libc::c_int,
    buf: *mut libc::c_char,
    bufsize: size_t,
) -> libc::c_int {
    setlocale_null_r_unlocked(category, buf, bufsize)
}