pub unsafe extern "C" fn quotearg_n_style_mem(
    n: libc::c_int,
    s: quoting_style,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    let o: quoting_options = quoting_options_from_style(s);
    quotearg_n_options(n, arg, argsize, &o)
}