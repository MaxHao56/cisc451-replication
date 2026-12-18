pub unsafe extern "C" fn quotearg_style(
    mut s: quoting_style,
    mut arg: *const libc::c_char,
) -> *mut libc::c_char {
    return quotearg_n_style(0 as libc::c_int, s, arg);
}