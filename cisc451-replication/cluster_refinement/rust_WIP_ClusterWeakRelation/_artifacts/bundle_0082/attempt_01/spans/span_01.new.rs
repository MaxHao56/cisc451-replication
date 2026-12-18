pub unsafe extern "C" fn quotearg_n_custom_mem(
    n: libc::c_int,
    left_quote: *const libc::c_char,
    right_quote: *const libc::c_char,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    let mut o: quoting_options = default_quoting_options;
    set_custom_quoting(&mut o, left_quote, right_quote);
    quotearg_n_options(n, arg, argsize, &mut o)
}