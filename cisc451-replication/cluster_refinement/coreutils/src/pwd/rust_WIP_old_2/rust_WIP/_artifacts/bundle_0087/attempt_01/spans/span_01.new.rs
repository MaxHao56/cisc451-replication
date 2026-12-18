pub unsafe extern "C" fn quote_n(
    n: libc::c_int,
    arg: *const libc::c_char,
) -> *const libc::c_char {
    quote_n_mem(n, arg, u64::MAX)
}