pub unsafe extern "C" fn quotearg_n_style_mem(
    mut n: libc::c_int,
    mut s: quoting_style,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    let o: quoting_options = quoting_options_from_style(s);
    return quotearg_n_options(n, arg, argsize, &o);
}