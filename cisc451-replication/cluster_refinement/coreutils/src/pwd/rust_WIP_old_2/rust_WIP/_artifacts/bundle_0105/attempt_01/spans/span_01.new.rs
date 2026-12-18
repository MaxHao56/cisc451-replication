pub unsafe extern "C" fn quote_n_mem(
    n: libc::c_int,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *const libc::c_char {
    quotearg_n_options(n, arg, argsize, &mut quote_quoting_options)
}