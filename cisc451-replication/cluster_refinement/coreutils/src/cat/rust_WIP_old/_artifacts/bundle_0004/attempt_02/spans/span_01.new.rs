pub fn quotearg_colon(arg: *const libc::c_char) -> *mut libc::c_char {
    unsafe { quotearg_char(arg, ':' as i32 as libc::c_char) }
}
#[no_mangle]
p