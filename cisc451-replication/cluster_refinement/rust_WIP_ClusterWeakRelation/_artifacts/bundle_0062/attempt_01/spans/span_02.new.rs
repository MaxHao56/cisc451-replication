pub unsafe extern "C" fn quotearg_n_mem(
    n: libc::c_int,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    quotearg_n_options(n, arg, argsize, &mut default_quoting_options)
}