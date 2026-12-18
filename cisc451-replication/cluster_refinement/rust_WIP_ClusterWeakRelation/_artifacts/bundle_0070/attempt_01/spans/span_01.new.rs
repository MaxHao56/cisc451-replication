pub unsafe extern "C" fn quotearg_n(
    n: libc::c_int,
    arg: *const libc::c_char,
) -> *mut libc::c_char {
    quotearg_n_options(
        n,
        arg,
        u64::MAX,
        &mut default_quoting_options,
    )
}