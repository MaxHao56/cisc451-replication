pub unsafe extern "C" fn quotearg_alloc(
    arg: *const libc::c_char,
    argsize: size_t,
    o: *const quoting_options,
) -> *mut libc::c_char {
    quotearg_alloc_mem(arg, argsize, 0 as *mut size_t, o)
}