unsafe extern "C" fn dump_remainder(
    mut want_header: bool,
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
) -> uintmax_t {
    let mut n_written: uintmax_t = 0;
    let mut n_remaining: uintmax_t = n_bytes;
    n_written = 0 as libc::c_int as uintmax_t;
    loop {
        let mut buffer: [libc::c_char; 8192] = [0; 8192];
        let mut n: size_t = if n_remaining < 8192 as libc::c_int as libc::c_ulong {
            n_remaining
        } else {
            8192 as libc::c_int as libc::c_ulong
        };
        let mut bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            n,
        );
        if bytes_read == -(1 as libc::c_int) as size_t {
            if *__errno_location() != 11 as libc::c_int {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            pretty_filename,
                        ),
                    );
                    if 1 as libc::c_int != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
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
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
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
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
            break;
        } else {
            if bytes_read == 0 as libc::c_int as libc::c_ulong {
                break;
            }
            if want_header {
                write_header(pretty_filename);
                want_header = 0 as libc::c_int != 0;
            }
            xwrite_stdout(buffer.as_mut_ptr(), bytes_read);
            n_written = (n_written as libc::c_ulong).wrapping_add(bytes_read)
                as uintmax_t as uintmax_t;
            if !(n_bytes != 18446744073709551615 as libc::c_ulong) {
                continue;
            }
            n_remaining = (n_remaining as libc::c_ulong).wrapping_sub(bytes_read)
                as uintmax_t as uintmax_t;
            if n_remaining == 0 as libc::c_int as libc::c_ulong
                || n_bytes
                    == (18446744073709551615 as libc::c_ulong)
                        .wrapping_sub(1 as libc::c_int as libc::c_ulong)
            {
                break;
            }
        }
    }
    return n_written;
}