pub fn quote_mem(arg: *const libc::c_char, argsize: size_t) -> *const libc::c_char {
    unsafe { quote_n_mem(0, arg, argsize) }
}
#[no_mangle]
pub unsafe extern "C" fn quote_n(
 