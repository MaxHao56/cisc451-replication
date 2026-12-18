pub unsafe extern "C" fn rotr32(mut x: uint32_t, mut n: libc::c_int) -> uint32_t {
    return (x >> n | x << 32 as libc::c_int - n) & 4294967295 as libc::c_uint;
}