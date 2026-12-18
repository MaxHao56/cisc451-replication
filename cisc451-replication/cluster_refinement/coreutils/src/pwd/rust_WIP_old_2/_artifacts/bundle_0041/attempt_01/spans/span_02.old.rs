pub unsafe extern "C" fn quote_n(
    mut n: libc::c_int,
    mut arg: *const libc::c_char,
) -> *const libc::c_char {
    return quote_n_mem(n, arg, 18446744073709551615 as libc::c_ulong);
}