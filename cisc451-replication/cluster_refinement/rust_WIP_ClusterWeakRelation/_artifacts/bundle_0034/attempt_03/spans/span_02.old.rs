pub unsafe extern "C" fn __gl_stdbit_ctzl(mut n: libc::c_ulong) -> libc::c_int {
    return (if n != 0 {
        n.trailing_zeros() as i32 as libc::c_ulong
    } else {
        (8 as libc::c_int as libc::c_ulong)
            .wrapping_mul(::core::mem::size_of::<libc::c_ulong>() as libc::c_ulong)
    }) as libc::c_int;
}