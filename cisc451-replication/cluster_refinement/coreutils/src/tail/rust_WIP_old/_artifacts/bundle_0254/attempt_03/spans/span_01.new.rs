unsafe extern "C" fn dump_remainder(
    mut want_header: bool,
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
) -> uintmax_t {
    let mut n_written: uintmax_t = 0;
    let mut n_remaining: uintmax_t = n_bytes;
    n_written = 0;
    loop {
        let mut buffer: [libc::c_char; 8192] = [0; 8192];
        let mut n: size_t = if n_remaining < 8192 {
            n_remaining
        } else {
            8192
        };
        let bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            n,
        );
        if bytes_read == (usize::MAX as uintmax_t) {
            if *__errno_location() != 11 {
                if 0 != 0 {
                    error(
                        1,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            pretty_filename,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    ({
                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"error reading %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                pretty_filename,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                    ({
                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"error reading %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                pretty_filename,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
            }
            break;
        } else {
            if bytes_read == 0 {
                break;
            }
            if want_header {
                write_header(pretty_filename);
                want_header = false;
            }
            xwrite_stdout(buffer.as_mut_ptr(), bytes_read);
            n_written = n_written.wrapping_add(bytes_read as uintmax_t);
            if n_bytes != u64::MAX {
                n_remaining = n_remaining.wrapping_sub(bytes_read as uintmax_t);
                if n_remaining == 0
                    || n_bytes == u64::MAX.wrapping_sub(1)
                {
                    break;
                }
            } else {
                continue;
            }
        }
    }
    return n_written;
}
unsafe extern "C" fn xlseek(
    mut fd: libc::c_int,
    mut offset: off_t,
    mut whence: libc::c_int,
 