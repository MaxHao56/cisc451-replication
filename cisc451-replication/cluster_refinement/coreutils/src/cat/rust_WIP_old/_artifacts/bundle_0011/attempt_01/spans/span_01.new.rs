pub fn quotearg_alloc(
    arg: *const libc::c_char,
    argsize: size_t,
    o: *const quoting_options,
) -> *mut libc::c_char {
    unsafe { quotearg_alloc_mem(arg, argsize, std::ptr::null_mut(), o) }
}