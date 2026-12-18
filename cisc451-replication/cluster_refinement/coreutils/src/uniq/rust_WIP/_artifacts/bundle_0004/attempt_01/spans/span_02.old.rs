pub unsafe extern "C" fn quotearg_char(
    mut arg: *const libc::c_char,
    mut ch: libc::c_char,
) -> *mut libc::c_char {
    return quotearg_char_mem(arg, 18446744073709551615 as libc::c_ulong, ch);
}