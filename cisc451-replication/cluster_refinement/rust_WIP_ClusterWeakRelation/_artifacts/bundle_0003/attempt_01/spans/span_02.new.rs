pub unsafe extern "C" fn quote_mem(
    arg: *const libc::c_char,
    argsize: size_t,
) -> *const libc::c_char {
    quote_n_mem(0, arg, argsize)
}