unsafe extern "C" fn bytes_chunk_extract(
    mut k: intmax_t,
    mut n: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut file_size: off_t,
) {
    let mut start: off_t = 0;
    let mut end: off_t = 0;
    if (0 as libc::c_int as libc::c_long) < k && k <= n {} else {
        __assert_fail(
            b"0 < k && k <= n\0" as *const u8 as *const libc::c_char,
            b"split.c\0" as *const u8 as *const libc::c_char,
            1009 as libc::c_int as libc::c_uint,
            (*::core::mem::transmute::<
                &[u8; 76],
                &[libc::c_char; 76],
            >(
                b"void bytes_chunk_extract(intmax_t, intmax_t, char *, idx_t, ssize_t, off_t)\0",
            ))
                .as_ptr(),
        );
    }
    'c_14132: {
        if (0 as libc::c_int as libc::c_long) < k && k <= n {} else {
            __assert_fail(
                b"0 < k && k <= n\0" as *const u8 as *const libc::c_char,
                b"split.c\0" as *const u8 as *const libc::c_char,
                1009 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 76],
                    &[libc::c_char; 76],
                >(
                    b"void bytes_chunk_extract(intmax_t, intmax_t, char *, idx_t, ssize_t, off_t)\0",
                ))
                    .as_ptr(),
            );
        }
    };
    start = (k - 1 as libc::c_int as libc::c_long) * (file_size / n)
        + (if (k - 1 as libc::c_int as libc::c_long) < file_size % n {
            k - 1 as libc::c_int as libc::c_long
        } else {
            file_size % n
        });
    end = if k == n {
        file_size
    } else {
        k * (file_size / n) + (if k < file_size % n { k } else { file_size % n })
    };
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
    while start < end {
        let mut n_read: ssize_t = 0;
        if 0 as libc::c_int as libc::c_long <= initial_read {
            n_read = initial_read;
            initial_read = -(1 as libc::c_int) as ssize_t;
        } else {
            n_read = read(0 as libc::c_int, buf as *mut libc::c_void, bufsize as size_t);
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
        n_read = if n_read < end - start { n_read } else { end - start };
        if full_write(1 as libc::c_int, buf as *const libc::c_void, n_read as size_t)
            != n_read as libc::c_ulong && !ignorable(*__errno_location())
        {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        b"-\0" as *const u8 as *const libc::c_char,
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
                            b"-\0" as *const u8 as *const libc::c_char,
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
                            b"-\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        start += n_read;
    }
}