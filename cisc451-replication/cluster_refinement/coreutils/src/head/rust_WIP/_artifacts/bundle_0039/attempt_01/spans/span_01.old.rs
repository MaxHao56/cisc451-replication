pub unsafe extern "C" fn quote_n_mem(
    mut n: libc::c_int,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *const libc::c_char {
    return quotearg_n_options(n, arg, argsize, &mut quote_quoting_options);
}