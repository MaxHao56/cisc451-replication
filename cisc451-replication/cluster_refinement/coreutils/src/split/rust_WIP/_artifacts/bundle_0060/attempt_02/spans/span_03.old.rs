pub unsafe extern "C" fn quotearg_custom(
    mut left_quote: *const libc::c_char,
    mut right_quote: *const libc::c_char,
    mut arg: *const libc::c_char,
) -> *mut libc::c_char {
    return quotearg_n_custom(0 as libc::c_int, left_quote, right_quote, arg);
}