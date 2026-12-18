pub unsafe extern "C" fn __gl_stdbit_clzll(n: libc::c_ulonglong) -> libc::c_int {
    if n != 0 {
        n.leading_zeros() as i32
    } else {
        (8 * std::mem::size_of::<libc::c_ulonglong>() as usize) as i32
    }
}
#