pub unsafe extern "C" fn quotearg_alloc(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
    mut o: *const quoting_options,
) -> *mut libc::c_char {
    quotearg_alloc_mem(arg, argsize, std::ptr::null_mut(), o)
}