pub unsafe extern "C" fn quote_mem(
    mut arg: *const libc::c_char,
    mut argsize: size_t,
) -> *const libc::c_char {
    return quote_n_mem(0 as libc::c_int, arg, argsize);
}