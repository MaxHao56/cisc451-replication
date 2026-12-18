pub unsafe extern "C" fn quote(mut arg: *const libc::c_char) -> *const libc::c_char {
    return quote_n(0 as libc::c_int, arg);
}