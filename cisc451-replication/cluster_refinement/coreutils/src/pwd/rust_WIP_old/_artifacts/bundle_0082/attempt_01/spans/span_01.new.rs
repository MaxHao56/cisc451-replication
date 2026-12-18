pub unsafe extern "C" fn quotearg_char(
    mut arg: *const libc::c_char,
    mut ch: libc::c_char,
) -> *mut libc::c_char {
    quotearg_char_mem(arg, u64::MAX, ch)
}