pub unsafe extern "C" fn xdectoumax(
    n_str: *const libc::c_char,
    min: uintmax_t,
    max: uintmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> uintmax_t {
    xnumtoumax(n_str, 10, min, max, suffixes, err, err_exit)
}