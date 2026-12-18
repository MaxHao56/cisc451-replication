unsafe extern "C" fn start_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> libc::c_int {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    while 0 < n_bytes {
        let bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192 as libc::c_int as size_t,
        );
        if bytes_read == 0 {
            return -1;
        }
        if (bytes_read as u64) == uintmax_t::MAX {
            if 0 != 0 {
                error(
                    0,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if 0 != 0 {
                    unreachable!();
                }
            } else {
                ({
                    let __errstatus: libc::c_int = 0;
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
                    let __errstatus: libc::c_int = 0;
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
            return 1;
        }
        *read_pos = (*read_pos).wrapping_add(bytes_read as uintmax_t);
        if (bytes_read as uintmax_t) <= n_bytes {
            n_bytes = n_bytes.wrapping_sub(bytes_read as uintmax_t);
        } else {
            let n_remaining: size_t = bytes_read.wrapping_sub(n_bytes as size_t);
            xwrite_stdout(
                &mut *buffer.as_mut_ptr().offset(n_bytes as isize),
                n_remaining,
            );
            break;
        }
    }
    0
}
unsafe extern "C" fn start_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
 