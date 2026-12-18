) -> *mut libc::c_char {
    return quotearg_char(arg, ':' as i32 as libc::c_char);
}
#[no_mangle]
p