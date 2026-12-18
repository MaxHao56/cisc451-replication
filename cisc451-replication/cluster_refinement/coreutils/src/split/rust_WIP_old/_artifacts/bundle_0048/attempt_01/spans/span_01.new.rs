pub unsafe extern "C" fn stdc_leading_zeros_ul(n: libc::c_ulong) -> libc::c_uint {
    __gl_stdbit_clzl(n) as libc::c_uint
}