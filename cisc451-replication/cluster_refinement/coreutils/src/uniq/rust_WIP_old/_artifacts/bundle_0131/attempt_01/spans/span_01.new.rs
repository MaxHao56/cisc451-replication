unsafe extern "C" fn mcel_ch(ch: char32_t, len: size_t) -> mcel_t {
    assert!(len > 0);
    assert!(len <= MCEL_LEN_MAX as size_t);
    assert!(ch <= MCEL_CHAR_MAX as char32_t);

    mcel_t {
        ch,
        err: 0,
        len: len as u8,
    }
}
#[inline]
unsafe extern "C" fn mcel_err(err: libc::c_uchar) -> mcel_t {
    assert!(MCEL_ERR_MIN as libc::c_int <= err as libc::c_int);
    mcel_t {
        ch: 0,
        err,
        len: 1,
 