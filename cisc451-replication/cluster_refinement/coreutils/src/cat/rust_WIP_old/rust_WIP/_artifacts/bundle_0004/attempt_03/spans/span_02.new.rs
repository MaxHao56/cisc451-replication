pub fn quotearg(arg: *const libc::c_char) -> *mut libc::c_char {
    unsafe { quotearg_n(0, arg) }
}