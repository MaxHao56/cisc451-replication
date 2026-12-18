pub unsafe extern "C" fn rotr8(mut x: uint8_t, mut n: libc::c_int) -> uint8_t {
    return ((x as libc::c_uint >> n | (x as libc::c_uint) << 8 as libc::c_int - n)
        & 255 as libc::c_int as libc::c_uint) as uint8_t;
}