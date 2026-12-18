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
        if 1 != 0 {
            unreachable!();
        }
    } else {
        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            saved_errno,
            gettext(b"write error\0" as *const u8 as *const libc::c_char),
        );
        if __errstatus != 0 {
            unreachable!();
        }

        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            saved_errno,
            gettext(b"write error\0" as *const u8 as *const libc::c_char),
        );
        if __errstatus != 0 {
            unreachable!();
        }
    };
}
#[inline]
unsafe extern "C" fn __gl_stdbit_clzll(mut n: libc::c_ulonglong) -> libc::c_int {
    return (if n != 0 {
        n.leading_zeros() as i32 as libc::c_ulong
 