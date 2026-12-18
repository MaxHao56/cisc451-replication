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
    if bytes_read == 0 {
        bytes_read = 8192;
    }
    pos = pos.wrapping_sub(bytes_read as off_t);
    if elseek(fd, pos, 0, pretty_filename) < 0 {
        return false;
    }
    bytes_read = safe_read(fd, buffer.as_mut_ptr() as *mut libc::c_void, bytes_read);
    if bytes_read == (usize::MAX as u64) as size_t {
        if false {
            error(
                0,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            if false {
                unreachable!();
            }
        } else {
            ({
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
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
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
        };
        return false;
    }
    let all_lines: bool = n_lines == 0;
    if n_lines != 0 && bytes_read != 0
        && buffer[bytes_read.wrapping_sub(1) as usize] as libc::c_int != line_end as libc::c_int
    {
        n_lines = n_lines.wrapping_sub(1);
    }
    loop {
        let mut n: size_t = bytes_read;
        while n != 0 {
            if all_lines {
                n = n.wrapping_sub(1);
            } else {
                let mut nl: *const libc::c_char = core::ptr::null();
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
            if fresh1 == 0 {
                if start_pos < pos {
                    let mut err: Copy_fd_status = COPY_FD_OK;
                    if elseek(fd, start_pos, 0, pretty_filename) < 0 {
                        return false;
                    }
                    err = copy_fd(fd, (pos - start_pos) as uintmax_t);
                    if err as libc::c_uint != COPY_FD_OK as libc::c_int as libc::c_uint {
                        diagnose_copy_fd_failure(err, pretty_filename);
                        return false;
                    }
                }
                xwrite_stdout(
                    buffer.as_mut_ptr(),
                    n.wrapping_add(1),
                );
                return elseek(
                    fd,
                    pos.wrapping_add(n as off_t).wrapping_add(1),
                    0,
                    pretty_filename,
                ) >= 0;
            }
        }
        if pos == start_pos {
            return true;
        }
        pos -= 8192;
        if elseek(fd, pos, 0, pretty_filename) < 0 {
            return false;
        }
        bytes_read = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192,
        );
        if bytes_read == (usize::MAX as u64) as size_t {
            if false {
                error(
                    0,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if false {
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
            return false;
        }
        if bytes_read == 0 {
            return true;
        }
    }
}
unsafe extern "C" fn elide_tail_lines_file(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_elide: uintmax_t,
    mut st: *const stat,
    mut current_pos: off_t,
) -> bool {
    let mut size: off_t = (*st).st_size;
    if presume_input_pipe as libc::c_int != 0
        || current_pos < 0 as libc::c_int as libc::c_long
        || size
            <= (if (0 as libc::c_int) < (*st).st_blksize
                && (*st).st_blksize as libc::c_ulong
                    <= (-(1 as libc::c_int) as size_t)
                        .wrapping_div(8 as libc::c_int as libc::c_ulong)
 