pub unsafe extern "C" fn quotearg_n_custom(
    n: libc::c_int,
    left_quote: *const libc::c_char,
    right_quote: *const libc::c_char,
    arg: *const libc::c_char,
) -> *mut libc::c_char {
    quotearg_n_custom_mem(
        n,
        left_quote,
        right_quote,
        arg,
        usize::MAX as size_t,
    )
}