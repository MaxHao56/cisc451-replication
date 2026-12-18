pub unsafe extern "C" fn quotearg_colon(mut arg: *const libc::c_char) -> *mut libc::c_char {
    quotearg_char(arg, ':' as i32 as libc::c_char)
}
#[no_mangle]
p