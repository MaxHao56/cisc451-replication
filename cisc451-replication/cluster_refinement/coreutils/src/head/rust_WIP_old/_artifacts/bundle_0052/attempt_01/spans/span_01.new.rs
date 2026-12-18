pub unsafe extern "C" fn quotearg_style(
    s: quoting_style,
    arg: *const libc::c_char,
) -> *mut libc::c_char {
    quotearg_n_style(0, s, arg)
}