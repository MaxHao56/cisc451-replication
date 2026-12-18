pub unsafe extern "C" fn quotearg_mem(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *mut libc::c_char {
    return quotearg_n_mem(0 as libc::c_int, arg, argsize);
}