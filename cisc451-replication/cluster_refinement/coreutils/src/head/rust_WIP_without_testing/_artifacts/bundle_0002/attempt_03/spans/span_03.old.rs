pub unsafe extern "C" fn quotearg_alloc(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
    mut o: *const quoting_options,
) -> *mut libc::c_char {
    return quotearg_alloc_mem(arg, argsize, 0 as *mut size_t, o);
}