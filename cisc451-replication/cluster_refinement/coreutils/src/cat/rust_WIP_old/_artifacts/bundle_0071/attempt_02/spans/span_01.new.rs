pub fn quotearg_style(s: quoting_style, arg: *const libc::c_char) -> *mut libc::c_char {
    unsafe { quotearg_n_style(0, s, arg) }
}
#[no_mangle]
pub fn quotearg_style_mem(
 