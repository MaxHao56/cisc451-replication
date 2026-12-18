pub unsafe extern "C" fn stdc_leading_zeros_ull(
    mut n: libc::c_ulonglong,
) -> libc::c_uint {
    return __gl_stdbit_clzll(n) as libc::c_uint;
}