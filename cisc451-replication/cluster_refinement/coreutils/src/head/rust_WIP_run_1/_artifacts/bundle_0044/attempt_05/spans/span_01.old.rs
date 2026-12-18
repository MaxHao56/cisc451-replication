unsafe extern "C" fn elide_tail_lines_seekable(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut start_pos: off_t,
    mut size: off_t,
) -> bool {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    let mut bytes_read: size_t = 0;
    let mut pos: off_t = size;
    bytes_read = ((pos - start_pos) % 8192 as libc::c_int as libc::c_long) as size_t;
    if bytes_read == 0 as libc::c_int as libc::c_ulong {
        bytes_read = 8192 as libc::c_int as size_t;
    }
    pos = (pos as libc::c_ulong).wrapping_sub(bytes_read) as off_t as off_t;
    if elseek(fd, pos, 0 as libc::c_int, pretty_filename)
        < 0 as libc::c_int as libc::c_long
    {
        return 0 as libc::c_int != 0;
    }
    bytes_read = safe_read(fd, buffer.as_mut_ptr() as *mut libc::c_void, bytes_read);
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
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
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
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        return 0 as libc::c_int != 0;
    }
    let all_lines: bool = n_lines == 0;
    if n_lines != 0 && bytes_read != 0
        && buffer[bytes_read.wrapping_sub(1 as libc::c_int as libc::c_ulong) as usize]
            as libc::c_int != line_end as libc::c_int
    {
        n_lines = n_lines.wrapping_sub(1);
        n_lines;
    }
    loop {
        let mut n: size_t = bytes_read;
        while n != 0 {
            if all_lines {
                n = (n as libc::c_ulong).wrapping_sub(1 as libc::c_int as libc::c_ulong)
                    as size_t as size_t;
            } else {
                let mut nl: *const libc::c_char = 0 as *const libc::c_char;
                nl = memrchr(
                    buffer.as_mut_ptr() as *const libc::c_void,
                    line_end as libc::c_int,
                    n,
                ) as *const libc::c_char;
                if nl.is_null() {
                    break;
                }
                n = nl.offset_from(buffer.as_mut_ptr()) as libc::c_long as size_t;
            }
            let fresh1 = n_lines;
            n_lines = n_lines.wrapping_sub(1);
            if fresh1 == 0 as libc::c_int as libc::c_ulong {
                if start_pos < pos {
                    let mut err: Copy_fd_status = COPY_FD_OK;
                    if elseek(fd, start_pos, 0 as libc::c_int, pretty_filename)
                        < 0 as libc::c_int as libc::c_long
                    {
                        return 0 as libc::c_int != 0;
                    }
                    err = copy_fd(fd, (pos - start_pos) as uintmax_t);
                    if err as libc::c_uint != COPY_FD_OK as libc::c_int as libc::c_uint {
                        diagnose_copy_fd_failure(err, pretty_filename);
                        return 0 as libc::c_int != 0;
                    }
                }
                xwrite_stdout(
                    buffer.as_mut_ptr(),
                    n.wrapping_add(1 as libc::c_int as libc::c_ulong),
                );
                return 0 as libc::c_int as libc::c_long
                    <= elseek(
                        fd,
                        (pos as libc::c_ulong)
                            .wrapping_add(n)
                            .wrapping_add(1 as libc::c_int as libc::c_ulong) as off_t,
                        0 as libc::c_int,
                        pretty_filename,
                    );
            }
        }
        if pos == start_pos {
            return 1 as libc::c_int != 0;
        }
        pos -= 8192 as libc::c_int as libc::c_long;
        if elseek(fd, pos, 0 as libc::c_int, pretty_filename)
            < 0 as libc::c_int as libc::c_long
        {
            return 0 as libc::c_int != 0;
        }
        bytes_read = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192 as libc::c_int as size_t,
        );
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
            return 0 as libc::c_int != 0;
        }
        if bytes_read == 0 as libc::c_int as libc::c_ulong {
            return 1 as libc::c_int != 0;
        }
    };
}