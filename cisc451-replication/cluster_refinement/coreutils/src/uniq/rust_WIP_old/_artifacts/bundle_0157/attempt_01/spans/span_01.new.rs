unsafe extern "C" fn mcel_err(err: libc::c_uchar) -> mcel_t {
    assert!(MCEL_ERR_MIN as libc::c_int <= err as libc::c_int);
    mcel_t {
        ch: 0,
        err,
        len: 1,
    }
}
#[inline]
unsafe extern "C" fn mcel_ch(mut ch: char32_t, mut len: size_t) -> mcel_t {
    if (0 as libc::c_int as libc::c_ulong) < len {} else {
        unreachable!();
 