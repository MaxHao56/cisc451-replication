pub unsafe extern "C" fn quotearg_colon_mem(
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    quotearg_char_mem(arg, argsize, ':' as i32 as libc::c_char)
}