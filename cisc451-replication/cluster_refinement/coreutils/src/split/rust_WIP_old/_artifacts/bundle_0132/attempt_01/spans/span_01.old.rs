pub unsafe extern "C" fn stdc_leading_zeros_ui(mut n: libc::c_uint) -> libc::c_uint {
    return __gl_stdbit_clz(n) as libc::c_uint;
}