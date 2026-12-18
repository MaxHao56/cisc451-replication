unsafe extern "C" fn start_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> libc::c_int {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    while (0 as libc::c_int as libc::c_ulong) < n_bytes {
        let mut bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192 as libc::c_int as size_t,
        );
        if bytes_read == 0 as libc::c_int as libc::c_ulong {
            return -(1 as libc::c_int);
        }
        if bytes_read == -(1 as libc::c_int) as size_t {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if 0 as libc::c_int != 0 as libc::c_int {
                    unreachable!();
                } else {};
            } else {
                ({
                    let __errstatus: libc::c_int = 0 as libc::c_int;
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
                    let __errstatus: libc::c_int = 0 as libc::c_int;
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
            return 1 as libc::c_int;
        }
        *read_pos = (*read_pos as libc::c_ulong).wrapping_add(bytes_read) as uintmax_t
            as uintmax_t;
        if bytes_read <= n_bytes {
            n_bytes = (n_bytes as libc::c_ulong).wrapping_sub(bytes_read) as uintmax_t
                as uintmax_t;
        } else {
            let mut n_remaining: size_t = bytes_read.wrapping_sub(n_bytes);
            xwrite_stdout(
                &mut *buffer.as_mut_ptr().offset(n_bytes as isize),
                n_remaining,
            );
            break;
        }
    }
    return 0 as libc::c_int;
}