unsafe extern "C" fn file_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut sb: *const stat,
    mut n_lines: uintmax_t,
    mut start_pos: off_t,
    mut end_pos: off_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    let mut buffer: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut bytes_read: size_t = 0;
    let mut bufsize: blksize_t = 8192 as libc::c_int;
    let mut pos: off_t = end_pos;
    let mut ok: bool = 1 as libc::c_int != 0;
    if n_lines == 0 as libc::c_int as libc::c_ulong {
        return 1 as libc::c_int != 0;
    }
    if (*sb).st_mode & 0o170000 as libc::c_int as libc::c_uint
        == 0o100000 as libc::c_int as libc::c_uint
    {} else {
        __assert_fail(
            b"((((sb->st_mode)) & 0170000) == (0100000))\0" as *const u8
                as *const libc::c_char,
            b"tail.c\0" as *const u8 as *const libc::c_char,
            543 as libc::c_int as libc::c_uint,
            (*::core::mem::transmute::<
                &[u8; 95],
                &[libc::c_char; 95],
            >(
                b"_Bool file_lines(const char *, int, const struct stat *, uintmax_t, off_t, off_t, uintmax_t *)\0",
            ))
                .as_ptr(),
        );
    }
    'c_10359: {
        if (*sb).st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o100000 as libc::c_int as libc::c_uint
        {} else {
            __assert_fail(
                b"((((sb->st_mode)) & 0170000) == (0100000))\0" as *const u8
                    as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                543 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 95],
                    &[libc::c_char; 95],
                >(
                    b"_Bool file_lines(const char *, int, const struct stat *, uintmax_t, off_t, off_t, uintmax_t *)\0",
                ))
                    .as_ptr(),
            );
        }
    };
    if (*sb).st_size % page_size == 0 as libc::c_int as libc::c_long {
        bufsize = (if 8192 as libc::c_int as libc::c_long > page_size {
            8192 as libc::c_int as libc::c_long
        } else {
            page_size
        }) as blksize_t;
    }
    buffer = xmalloc(bufsize as size_t) as *mut libc::c_char;
    bytes_read = ((pos - start_pos) % bufsize as libc::c_long) as size_t;
    if bytes_read == 0 as libc::c_int as libc::c_ulong {
        bytes_read = bufsize as size_t;
    }
    pos = (pos as libc::c_ulong).wrapping_sub(bytes_read) as off_t as off_t;
    xlseek(fd, pos, 0 as libc::c_int, pretty_filename);
    bytes_read = safe_read(fd, buffer as *mut libc::c_void, bytes_read);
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
        ok = 0 as libc::c_int != 0;
    } else {
        *read_pos = (pos as libc::c_ulong).wrapping_add(bytes_read);
        if bytes_read != 0
            && *buffer
                .offset(
                    bytes_read.wrapping_sub(1 as libc::c_int as libc::c_ulong) as isize,
                ) as libc::c_int != line_end as libc::c_int
        {
            n_lines = n_lines.wrapping_sub(1);
            n_lines;
        }
        's_79: loop {
            let mut n: size_t = bytes_read;
            while n != 0 {
                let mut nl: *const libc::c_char = 0 as *const libc::c_char;
                nl = memrchr(buffer as *const libc::c_void, line_end as libc::c_int, n)
                    as *const libc::c_char;
                if nl.is_null() {
                    break;
                }
                n = nl.offset_from(buffer) as libc::c_long as size_t;
                let fresh0 = n_lines;
                n_lines = n_lines.wrapping_sub(1);
                if !(fresh0 == 0 as libc::c_int as libc::c_ulong) {
                    continue;
                }
                xwrite_stdout(
                    nl.offset(1 as libc::c_int as isize),
                    bytes_read
                        .wrapping_sub(n.wrapping_add(1 as libc::c_int as libc::c_ulong)),
                );
                *read_pos = (*read_pos as libc::c_ulong)
                    .wrapping_add(
                        dump_remainder(
                            0 as libc::c_int != 0,
                            pretty_filename,
                            fd,
                            (end_pos as libc::c_ulong)
                                .wrapping_sub(
                                    (pos as libc::c_ulong).wrapping_add(bytes_read),
                                ),
                        ),
                    ) as uintmax_t as uintmax_t;
                break 's_79;
            }
            if pos == start_pos {
                xlseek(fd, start_pos, 0 as libc::c_int, pretty_filename);
                *read_pos = (start_pos as libc::c_ulong)
                    .wrapping_add(
                        dump_remainder(
                            0 as libc::c_int != 0,
                            pretty_filename,
                            fd,
                            end_pos as uintmax_t,
                        ),
                    );
                break;
            } else {
                pos -= bufsize as libc::c_long;
                xlseek(fd, pos, 0 as libc::c_int, pretty_filename);
                bytes_read = safe_read(
                    fd,
                    buffer as *mut libc::c_void,
                    bufsize as size_t,
                );
                if bytes_read == -(1 as libc::c_int) as size_t {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"error reading %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                pretty_filename,
                            ),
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
                    ok = 0 as libc::c_int != 0;
                    break;
                } else {
                    *read_pos = (pos as libc::c_ulong).wrapping_add(bytes_read);
                    if !(bytes_read > 0 as libc::c_int as libc::c_ulong) {
                        break;
                    }
                }
            }
        }
    }
    free(buffer as *mut libc::c_void);
    return ok;
}