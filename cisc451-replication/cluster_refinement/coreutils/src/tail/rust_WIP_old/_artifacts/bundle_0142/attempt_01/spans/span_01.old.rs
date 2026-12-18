pub unsafe extern "C" fn rotl16(mut x: uint16_t, mut n: libc::c_int) -> uint16_t {
    return (((x as libc::c_uint) << n | x as libc::c_uint >> 16 as libc::c_int - n)
        & 65535 as libc::c_int as libc::c_uint) as uint16_t;
}