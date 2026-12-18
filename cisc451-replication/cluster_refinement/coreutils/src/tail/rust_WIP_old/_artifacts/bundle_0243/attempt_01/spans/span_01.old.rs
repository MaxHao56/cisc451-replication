unsafe extern "C" fn start_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> libc::c_int {
    if n_lines == 0 as libc::c_int as libc::c_ulong {
        return 0 as libc::c_int;
    }
    loop {
        let mut buffer: [libc::c_char; 8192] = [0; 8192];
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
        let mut buffer_end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset(bytes_read as isize);
        *read_pos = (*read_pos as libc::c_ulong).wrapping_add(bytes_read) as uintmax_t
            as uintmax_t;
        let mut p: *mut libc::c_char = buffer.as_mut_ptr();
        loop {
            p = memchr(
                p as *const libc::c_void,
                line_end as libc::c_int,
                buffer_end.offset_from(p) as libc::c_long as libc::c_ulong,
            ) as *mut libc::c_char;
            if p.is_null() {
                break;
            }
            p = p.offset(1);
            p;
            n_lines = n_lines.wrapping_sub(1);
            if n_lines == 0 as libc::c_int as libc::c_ulong {
                if p < buffer_end {
                    xwrite_stdout(
                        p,
                        buffer_end.offset_from(p) as libc::c_long as size_t,
                    );
                }
                return 0 as libc::c_int;
            }
        }
    };
}