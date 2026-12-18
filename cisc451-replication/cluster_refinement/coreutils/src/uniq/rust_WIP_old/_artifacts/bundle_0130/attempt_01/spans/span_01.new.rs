unsafe extern "C" fn mcel_err(err: libc::c_uchar) -> mcel_t {
    assert!(MCEL_ERR_MIN as libc::c_int <= err as libc::c_int);
    mcel_t {
        ch: 0,
        err,
        len: 1,
    }
}
#[inline]
unsafe extern "C" fn mcel_isbasic(c: libc::c_char) -> bool {
    (0 <= c as i32 && (c as i32) < MCEL_ERR_MIN as i32)
}
#