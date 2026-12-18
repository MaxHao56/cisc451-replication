pub unsafe extern "C" fn __gl_stdbit_ctz(n: libc::c_uint) -> libc::c_int {
    if n != 0 {
        n.trailing_zeros() as i32
    } else {
        (8 * core::mem::size_of::<libc::c_uint>()) as libc::c_int
    }
}
#