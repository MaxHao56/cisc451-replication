pub unsafe extern "C" fn quotearg_style_mem(
    s: quoting_style,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    quotearg_n_style_mem(0, s, arg, argsize)
}