pub unsafe extern "C" fn xdectoimax(
    n_str: *const libc::c_char,
    min: intmax_t,
    max: intmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> intmax_t {
    xnumtoimax(n_str, 10, min, max, suffixes, err, err_exit)
}