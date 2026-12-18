pub unsafe extern "C" fn stdc_leading_zeros_ull(
    n: libc::c_ulonglong,
) -> libc::c_uint {
    __gl_stdbit_clzll(n) as libc::c_uint
}