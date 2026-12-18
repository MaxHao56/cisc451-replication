pub fn quotearg_custom_mem(
    left_quote: *const libc::c_char,
    right_quote: *const libc::c_char,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    unsafe {
        quotearg_n_custom_mem(
            0,
            left_quote,
            right_quote,
            arg,
            argsize,
 