pub unsafe extern "C" fn rotl64(mut x: uint64_t, mut n: libc::c_int) -> uint64_t {
    return (x << n | x >> 64 as libc::c_int - n) & 18446744073709551615 as libc::c_ulong;
}