pub unsafe extern "C" fn quotearg_n(
    mut n: libc::c_int,
    mut arg: *const libc::c_char,
) -> *mut libc::c_char {
    return quotearg_n_options(
        n,
        arg,
        18446744073709551615 as libc::c_ulong,
        &mut default_quoting_options,
    );
}