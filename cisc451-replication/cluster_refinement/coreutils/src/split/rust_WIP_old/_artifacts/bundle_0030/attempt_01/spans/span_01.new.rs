pub fn __gl_stdbit_ctzl(n: libc::c_ulong) -> libc::c_int {
    if n != 0 {
        n.trailing_zeros() as i32
    } else {
        (8 * std::mem::size_of::<libc::c_ulong>()) as libc::c_int
    }
}
#