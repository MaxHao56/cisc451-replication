pub unsafe extern "C" fn quotearg_style_mem(
    mut s: quoting_style,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    return quotearg_n_style_mem(0 as libc::c_int, s, arg, argsize);
}