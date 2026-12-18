pub unsafe extern "C" fn __gl_stdbit_clzl(n: libc::c_ulong) -> libc::c_int {
    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * core::mem::size_of::<libc::c_ulong>()) as libc::c_int
    }
}
#