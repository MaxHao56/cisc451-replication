unsafe extern "C" fn write_error() {
    let saved_errno: libc::c_int = *__errno_location();
    fflush_unlocked(stdout);
    fpurge(stdout);
    clearerr_unlocked(stdout);
    if false {
        error(
            1,
            saved_errno,
            gettext(b"write error\0" as *const u8 as *const libc::c_char),
        );
        unreachable!();
    } else {
        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            saved_errno,
            gettext(b"write error\0" as *const u8 as *const libc::c_char),
        );
        unreachable!();

        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            saved_errno,
            gettext(b"write error\0" as *const u8 as *const libc::c_char),
        );
        unreachable!();
    };
}
#[inline]
unsafe extern "C" fn c32isblank(mut wc: wint_t) -> libc::c_int {
    iswblank(wc)
}
#[inline]
unsafe extern "C" fn mcel_ch(ch: char32_t, len: size_t) -> mcel_t {
    assert!(len > 0);
    assert!(len <= MCEL_LEN_MAX as size_t);
    assert!(ch <= MCEL_CHAR_MAX as char32_t);

 