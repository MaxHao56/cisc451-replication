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
unsafe extern "C" fn get_stat_mtime(mut st: *const stat) -> timespec {
    return (*st).st_mtim;
}
#[inline]
unsafe extern "C" fn xset_binary_mode_error() {}
#[inline]
unsafe extern "C" fn xset_binary_mode(mut fd: libc::c_int, mut mode: libc::c_int) {
    if set_binary_mode(fd, mode) < 0 {
        xset_binary_mode_error();
 