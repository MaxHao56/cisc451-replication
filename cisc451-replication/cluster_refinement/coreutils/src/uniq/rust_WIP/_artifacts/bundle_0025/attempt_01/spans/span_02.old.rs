pub unsafe extern "C" fn quotearg_n_mem(
    mut n: libc::c_int,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    return quotearg_n_options(n, arg, argsize, &mut default_quoting_options);
}