pub fn quotearg_custom(
    left_quote: *const libc::c_char,
    right_quote: *const libc::c_char,
    arg: *const libc::c_char,
) -> *mut libc::c_char {
    unsafe {
 