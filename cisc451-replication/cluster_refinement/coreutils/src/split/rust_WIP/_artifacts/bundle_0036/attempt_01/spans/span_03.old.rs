pub unsafe extern "C" fn xdectoimax(
    mut n_str: *const libc::c_char,
    mut min: intmax_t,
    mut max: intmax_t,
    mut suffixes: *const libc::c_char,
    mut err: *const libc::c_char,
    mut err_exit: libc::c_int,
) -> intmax_t {
    return xnumtoimax(n_str, 10 as libc::c_int, min, max, suffixes, err, err_exit);
}