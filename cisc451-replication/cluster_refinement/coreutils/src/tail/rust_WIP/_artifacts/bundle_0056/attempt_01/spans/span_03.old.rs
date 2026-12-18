pub unsafe extern "C" fn rotl_sz(mut x: size_t, mut n: libc::c_int) -> size_t {
    return (x << n
        | x
            >> (8 as libc::c_int as libc::c_ulong)
                .wrapping_mul(::core::mem::size_of::<size_t>() as libc::c_ulong)
                .wrapping_sub(n as libc::c_ulong))
        & 18446744073709551615 as libc::c_ulong;
}