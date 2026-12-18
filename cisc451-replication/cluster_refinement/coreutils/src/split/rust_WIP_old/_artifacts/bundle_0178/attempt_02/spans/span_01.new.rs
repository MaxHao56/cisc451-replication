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
    if 0 < k && k <= n {
    } else {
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
        if 0 < k && k <= n {
        } else {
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
    start = (k - 1) * (file_size / n)
        + if (k - 1) < file_size % n {
            k - 1
        } else {
            file_size % n
        };
    end = if k == n {
        file_size
    } else {
        k * (file_size / n) + if k < file_size % n { k } else { file_size % n }
    };
    if start < initial_read {
        memmove(
            buf as *mut libc::c_void,
            buf.offset(start as isize) as *const libc::c_void,
            (initial_read - start) as libc::c_ulong,
        );
        initial_read -= start;
    } else {
        if initial_read < start {
            if lseek(0, start - initial_read, 1) < 0 {
                if 0 != 0 {
                    error(
                        1,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
            }
            initial_read = -1;
        }
    }
    while start < end {
        let mut n_read: ssize_t = 0;
        if initial_read >= 0 {
            n_read = initial_read;
            initial_read = -1;
        } else {
            n_read = read(0, buf as *mut libc::c_void, bufsize as size_t);
            if n_read < 0 {
                if 0 != 0 {
                    error(
                        1,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
            }
        }
        if n_read == 0 {
            break;
        }
        n_read = if n_read < end - start { n_read } else { end - start };
        if full_write(1, buf as *const libc::c_void, n_read as size_t) as ssize_t != n_read
            && !ignorable(*__errno_location())
        {
            if 0 != 0 {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        b"-\0" as *const u8 as *const libc::c_char,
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            b"-\0" as *const u8 as *const libc::c_char,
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            b"-\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
            };
        }
        start += n_read;
    }
}
unsafe extern "C" fn ofile_open(
    mut files: *mut of_t,
    mut i_check: idx_t,
    mut nfiles: idx_t,
) -> bool {
    let mut file_limit: bool = false;
    if (*files.offset(i_check as isize)).ofd <= OFD_NEW as libc::c_int {
        let mut fd: libc::c_int = 0;
        let mut i_reopen: idx_t = if i_check != 0 {
            i_check - 1
        } else {
            nfiles - 1
        };
        loop {
            if (*files.offset(i_check as isize)).ofd == OFD_NEW as libc::c_int {
                fd = create((*files.offset(i_check as isize)).of_name);
            } else {
                fd = open_safer(
                    (*files.offset(i_check as isize)).of_name,
                    0o1 | 0 | 0o2000 | 0o4000,
                );
            }
            if 0 <= fd {
                break;
            }
            if !(*__errno_location() == 24 || *__errno_location() == 23) {
                if false {
                    error(
 