unsafe extern "C" fn xwrite_stdout(
    mut buffer: *const libc::c_char,
    mut n_bytes: size_t,
) {
    if n_bytes > 0
        && fwrite_unlocked(
            buffer as *const libc::c_void,
            1 as size_t,
            n_bytes,
            stdout,
        ) < n_bytes
    {
        clearerr_unlocked(stdout);
        fpurge(stdout);
        if false {
            error(
                1,
                *__errno_location(),
                gettext(b"error writing %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(
                    shell_escape_always_quoting_style,
                    b"standard output\0" as *const u8 as *const libc::c_char,
                ),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"error writing %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(
                    shell_escape_always_quoting_style,
                    b"standard output\0" as *const u8 as *const libc::c_char,
                ),
            );
            unreachable!();

            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"error writing %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(
                    shell_escape_always_quoting_style,
                    b"standard output\0" as *const u8 as *const libc::c_char,
                ),
            );
            unreachable!();
        };
    }
}
unsafe extern "C" fn copy_fd(
    src_fd: libc::c_int,
    mut n_bytes: uintmax_t,
) -> Copy_fd_status {
    let mut buf: [libc::c_char; 8192] = [0; 8192];
    let buf_size = buf.len() as size_t;

    while n_bytes > 0 {
        let n_to_read = buf_size.min(n_bytes as size_t);
        let n_read = safe_read(
 