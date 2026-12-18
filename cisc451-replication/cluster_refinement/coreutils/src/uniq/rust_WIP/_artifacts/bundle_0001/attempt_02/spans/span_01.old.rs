pub unsafe extern "C" fn mcel_ch(mut ch: char32_t, mut len: size_t) -> mcel_t {
    if (0 as libc::c_int as libc::c_ulong) < len {} else {
        unreachable!();
    };
    if len <= MCEL_LEN_MAX as libc::c_int as libc::c_ulong {} else {
        unreachable!();
    };
    if ch <= MCEL_CHAR_MAX as libc::c_int as libc::c_uint {} else {
        unreachable!();
    };
    return {
        let mut init = mcel_t {
            ch: ch,
            err: 0,
            len: len as libc::c_uchar,
        };
        init
    };
}