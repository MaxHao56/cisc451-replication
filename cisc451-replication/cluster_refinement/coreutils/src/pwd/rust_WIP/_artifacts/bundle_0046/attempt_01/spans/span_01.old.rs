pub unsafe extern "C" fn quotearg_custom_mem(
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    return quotearg_n_custom_mem(
        0 as libc::c_int,
        left_quote,
        right_quote,
        arg,
        argsize,
    );
}