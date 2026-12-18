unsafe extern "C" fn lines_chunk_split(
    mut k: intmax_t,
    mut n: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut file_size: off_t,
) {
    if n != 0 && k <= n {} else {
        __assert_fail(
            b"n && k <= n\0" as *const u8 as *const libc::c_char,
            b"split.c\0" as *const u8 as *const libc::c_char,
            880 as libc::c_int as libc::c_uint,
            (*::core::mem::transmute::<
                &[u8; 74],
                &[libc::c_char; 74],
            >(
                b"void lines_chunk_split(intmax_t, intmax_t, char *, idx_t, ssize_t, off_t)\0",
            ))
                .as_ptr(),
        );
    }
    'c_13572: {
        if n != 0 && k <= n {} else {
            __assert_fail(
                b"n && k <= n\0" as *const u8 as *const libc::c_char,
                b"split.c\0" as *const u8 as *const libc::c_char,
                880 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 74],
                    &[libc::c_char; 74],
                >(
                    b"void lines_chunk_split(intmax_t, intmax_t, char *, idx_t, ssize_t, off_t)\0",
                ))
                    .as_ptr(),
            );
        }
    };
    let mut rem_bytes: intmax_t = file_size % n;
    let mut chunk_size: off_t = file_size / n;
    let mut chunk_no: intmax_t = 1 as libc::c_int as intmax_t;
    let mut chunk_end: off_t = chunk_size
        + ((0 as libc::c_int as libc::c_long) < rem_bytes) as libc::c_int
            as libc::c_long;
    let mut n_written: off_t = 0 as libc::c_int as off_t;
    let mut new_file_flag: bool = 1 as libc::c_int != 0;
    let mut chunk_truncated: bool = 0 as libc::c_int != 0;
    if k > 1 as libc::c_int as libc::c_long
        && (0 as libc::c_int as libc::c_long) < file_size
    {
        let mut start: off_t = (k - 1 as libc::c_int as libc::c_long) * chunk_size
            + (if (k - 1 as libc::c_int as libc::c_long) < rem_bytes {
                k - 1 as libc::c_int as libc::c_long
            } else {
                rem_bytes
            }) - 1 as libc::c_int as libc::c_long;
        if start < initial_read {
            memmove(
                buf as *mut libc::c_void,
                buf.offset(start as isize) as *const libc::c_void,
                (initial_read - start) as libc::c_ulong,
            );
            initial_read -= start;
        } else {
            if initial_read < start
                && lseek(0 as libc::c_int, start - initial_read, 1 as libc::c_int)
                    < 0 as libc::c_int as libc::c_long
            {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            infile,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                infile,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                infile,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
            initial_read = -(1 as libc::c_int) as ssize_t;
        }
        n_written = start;
        chunk_no = k - 1 as libc::c_int as libc::c_long;
        chunk_end = start + 1 as libc::c_int as libc::c_long;
    }
    while n_written < file_size {
        let mut bp: *mut libc::c_char = buf;
        let mut eob: *mut libc::c_char = 0 as *mut libc::c_char;
        let mut n_read: ssize_t = 0;
        if 0 as libc::c_int as libc::c_long <= initial_read {
            n_read = initial_read;
            initial_read = -(1 as libc::c_int) as ssize_t;
        } else {
            n_read = read(
                0 as libc::c_int,
                buf as *mut libc::c_void,
                (if bufsize < file_size - n_written {
                    bufsize
                } else {
                    file_size - n_written
                }) as size_t,
            );
            if n_read < 0 as libc::c_int as libc::c_long {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            infile,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                infile,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                infile,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
        }
        if n_read == 0 as libc::c_int as libc::c_long {
            break;
        }
        chunk_truncated = 0 as libc::c_int != 0;
        eob = buf.offset(n_read as isize);
        while bp != eob {
            let mut to_write: idx_t = 0;
            let mut next: bool = 0 as libc::c_int != 0;
            let mut skip: off_t = if n_read
                < (if 0 as libc::c_int as libc::c_long
                    > chunk_end - 1 as libc::c_int as libc::c_long - n_written
                {
                    0 as libc::c_int as libc::c_long
                } else {
                    chunk_end - 1 as libc::c_int as libc::c_long - n_written
                })
            {
                n_read
            } else if 0 as libc::c_int as libc::c_long
                > chunk_end - 1 as libc::c_int as libc::c_long - n_written
            {
                0 as libc::c_int as libc::c_long
            } else {
                chunk_end - 1 as libc::c_int as libc::c_long - n_written
            };
            let mut bp_out: *mut libc::c_char = memchr(
                bp.offset(skip as isize) as *const libc::c_void,
                eolchar,
                (n_read - skip) as libc::c_ulong,
            ) as *mut libc::c_char;
            if !bp_out.is_null() {
                bp_out = bp_out.offset(1);
                bp_out;
                next = 1 as libc::c_int != 0;
            } else {
                bp_out = eob;
            }
            to_write = bp_out.offset_from(bp) as libc::c_long;
            if k == chunk_no {
                if full_write(
                    1 as libc::c_int,
                    bp as *const libc::c_void,
                    to_write as size_t,
                ) != to_write as libc::c_ulong
                {
                    write_error();
                }
            } else if k == 0 {
                cwrite(new_file_flag, bp, to_write);
            }
            n_written += to_write;
            bp = bp.offset(to_write as isize);
            n_read -= to_write;
            new_file_flag = next;
            while next as libc::c_int != 0 || chunk_end <= n_written {
                if !next && bp == eob {
                    chunk_truncated = 1 as libc::c_int != 0;
                    break;
                } else {
                    if k == chunk_no {
                        return;
                    }
                    chunk_end
                        += chunk_size
                            + (chunk_no < rem_bytes) as libc::c_int as libc::c_long;
                    chunk_no += 1;
                    chunk_no;
                    if chunk_end <= n_written {
                        if k == 0 {
                            cwrite(
                                1 as libc::c_int != 0,
                                0 as *const libc::c_char,
                                0 as libc::c_int as idx_t,
                            );
                        }
                    } else {
                        next = 0 as libc::c_int != 0;
                    }
                }
            }
        }
    }
    if chunk_truncated {
        chunk_no += 1;
        chunk_no;
    }
    if k == 0 {
        loop {
            let fresh17 = chunk_no;
            chunk_no = chunk_no + 1;
            if !(fresh17 <= n) {
                break;
            }
            cwrite(
                1 as libc::c_int != 0,
                0 as *const libc::c_char,
                0 as libc::c_int as idx_t,
            );
        }
    }
}