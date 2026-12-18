pub fn quotearg_mem(arg: *const libc::c_char, argsize: usize) -> *mut libc::c_char {
    unsafe { quotearg_n_mem(0, arg, argsize.try_into().unwrap()) }
}
#[no_mangle]
pub unsafe extern "C" fn quotearg_n_style(
 