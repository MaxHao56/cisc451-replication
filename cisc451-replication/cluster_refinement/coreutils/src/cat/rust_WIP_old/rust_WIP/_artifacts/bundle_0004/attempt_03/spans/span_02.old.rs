pub unsafe extern "C" fn quotearg(mut arg: *const libc::c_char) -> *mut libc::c_char {
    return quotearg_n(0 as libc::c_int, arg);
}