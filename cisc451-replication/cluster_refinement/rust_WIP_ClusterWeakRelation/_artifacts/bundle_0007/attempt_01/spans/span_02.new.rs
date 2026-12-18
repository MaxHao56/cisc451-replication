pub unsafe extern "C" fn quotearg_mem(
    arg: *const libc::c_char,
    argsize: size_t,
) -> *mut libc::c_char {
    quotearg_n_mem(0, arg, argsize)
}