pub unsafe extern "C" fn quotearg_custom_mem(
    left_quote: *const libc::c_char,
    right_quote: *const libc::c_char,
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    quotearg_n_custom_mem(0, left_quote, right_quote, arg, argsize)
}
#[no_mangle]
pub static mut quote_quoting_options: quoting_options = {
    let mut init = quoting_options {
        style: locale_quoting_style,
        flags: 0 as libc::c_int,
 