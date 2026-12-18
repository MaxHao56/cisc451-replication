pub unsafe extern "C" fn quotearg_colon_mem(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    return quotearg_char_mem(arg, argsize, ':' as i32 as libc::c_char);
}