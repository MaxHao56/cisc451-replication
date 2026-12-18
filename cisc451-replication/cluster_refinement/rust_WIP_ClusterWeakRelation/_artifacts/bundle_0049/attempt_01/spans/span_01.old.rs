pub unsafe extern "C" fn safe_write(
    mut fd: libc::c_int,
    mut buf: *const libc::c_void,
    mut count: size_t,
) -> size_t {
    loop {
        let mut result: ssize_t = write(fd, buf, count);
        if 0 as libc::c_int as libc::c_long <= result {
            return result as size_t
        } else {
            if *__errno_location() == 4 as libc::c_int {
                continue;
            }
            if *__errno_location() == 22 as libc::c_int
                && (SYS_BUFSIZE_MAX as libc::c_int as libc::c_ulong) < count
            {
                count = SYS_BUFSIZE_MAX as libc::c_int as size_t;
            } else {
                return result as size_t
            }
        }
    };
}