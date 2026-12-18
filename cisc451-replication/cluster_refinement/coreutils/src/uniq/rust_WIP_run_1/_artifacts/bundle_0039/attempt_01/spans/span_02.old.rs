pub unsafe extern "C" fn quotearg_n_custom(
    mut n: libc::c_int,
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
    mut arg: *const libc::c_char,
) -> *mut libc::c_char {
    return quotearg_n_custom_mem(
        n,
        left_quote,
        right_quote,
        arg,
        18446744073709551615 as libc::c_ulong,
    );
}