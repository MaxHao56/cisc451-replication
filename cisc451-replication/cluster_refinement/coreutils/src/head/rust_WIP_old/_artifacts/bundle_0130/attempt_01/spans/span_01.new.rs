unsafe extern "C" fn head_bytes(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut bytes_to_write: uintmax_t,
) -> bool {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    let mut bytes_to_read: size_t = 8192;
    while bytes_to_write != 0 {
        let mut bytes_read: size_t = 0;
        if bytes_to_write < bytes_to_read as uintmax_t {
            bytes_to_read = bytes_to_write as size_t;
        }
        bytes_read = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            bytes_to_read,
        );
        if bytes_read == -(1 as libc::c_int) as size_t {
            if false {
                error(
                    0,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, filename),
                );
                if false {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"error reading %s\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, filename),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"error reading %s\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, filename),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
            return false;
        }
        if bytes_read == 0 {
            break;
        }
        xwrite_stdout(buffer.as_mut_ptr(), bytes_read);
        bytes_to_write = bytes_to_write.wrapping_sub(bytes_read as uintmax_t);
    }
    true
}
unsafe extern "C" fn head_lines(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut lines_to_write: uintmax_t,
) -> bool {
 