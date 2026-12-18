unsafe extern "C" fn lines_chunk_split(
    mut k: intmax_t,
    mut n: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut file_size: off_t,
) {
    if n != 0 && k <= n {
        // Intentionally empty
    } else {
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
    if n != 0 && k <= n {
        // Intentionally empty
    } else {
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
    };
    let mut rem_bytes: intmax_t = file_size % n;
    let mut chunk_size: off_t = file_size / n;
    let mut chunk_no: intmax_t = 1;
    let mut chunk_end: off_t = chunk_size
        + ((0 as libc::c_long) < rem_bytes) as libc::c_long;
    let mut n_written: off_t = 0;
    let mut new_file_flag: bool = true;
    let mut chunk_truncated: bool = false;
    if k > 1 && 0 < file_size {
        let mut start: off_t = (k - 1) * chunk_size
            + if (k - 1) < rem_bytes {
                k - 1
            } else {
                rem_bytes
            } - 1;
        if start < initial_read {
            unsafe {
                memmove(
                    buf as *mut libc::c_void,
                    buf.offset(start as isize) as *const libc::c_void,
                    (initial_read - start) as libc::c_ulong,
                );
            }
            initial_read -= start;
        } else {
            if initial_read < start
                && unsafe { lseek(0, start - initial_read, 1) } < 0
            {
                if 0 != 0 {
                    error(
                        1,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
            initial_read = -1;
        }
        n_written = start;
        chunk_no = k - 1;
        chunk_end = start + 1;
    }
    while n_written < file_size {
        let mut bp: *mut libc::c_char = buf;
        let mut eob: *mut libc::c_char = std::ptr::null_mut();
        let mut n_read: ssize_t = 0;
        if 0 <= initial_read {
            n_read = initial_read;
            initial_read = -1;
        } else {
            n_read = unsafe {
                read(
                    0,
                    buf as *mut libc::c_void,
                    (if bufsize < file_size - n_written {
                        bufsize
                    } else {
                        file_size - n_written
                    }) as size_t,
                )
            };
            if n_read < 0 {
                if 0 != 0 {
                    error(
                        1,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        unsafe { *__errno_location() },
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
        }
        if n_read == 0 {
            break;
        }
        chunk_truncated = false;
        eob = unsafe { buf.offset(n_read as isize) };
        while bp != eob {
            let mut to_write: idx_t = 0;
            let mut next: bool = false;
            let mut skip: off_t = if n_read
                < (if 0 > chunk_end - 1 - n_written {
                    0
                } else {
                    chunk_end - 1 - n_written
                })
            {
                n_read
            } else if 0 > chunk_end - 1 - n_written {
                0
            } else {
                chunk_end - 1 - n_written
            };
            let mut bp_out: *mut libc::c_char = unsafe {
                memchr(
                    bp.offset(skip as isize) as *const libc::c_void,
                    eolchar,
                    (n_read - skip) as libc::c_ulong,
                ) as *mut libc::c_char
            };
            if !bp_out.is_null() {
                bp_out = unsafe { bp_out.offset(1) };
                next = true;
            } else {
                bp_out = eob;
            }
            to_write = unsafe { bp_out.offset_from(bp) as libc::c_long };
            if k == chunk_no {
                if unsafe {
                    full_write(
                        1,
                        bp as *const libc::c_void,
                        to_write as size_t,
                    )
                } != to_write as libc::c_ulong
                {
                    write_error();
                }
            } else if k == 0 {
                cwrite(new_file_flag, bp, to_write);
            }
            n_written += to_write;
            bp = unsafe { bp.offset(to_write as isize) };
            n_read -= to_write;
            new_file_flag = next;
            while next || chunk_end <= n_written {
                if !next && bp == eob {
                    chunk_truncated = true;
                    break;
                } else {
                    if k == chunk_no {
                        return;
                    }
                    chunk_end
                        += chunk_size
                            + (chunk_no < rem_bytes) as libc::c_long;
                    chunk_no += 1;
                    if chunk_end <= n_written {
                        if k == 0 {
                            cwrite(
                                true,
                                std::ptr::null(),
                                0,
                            );
                        }
                    } else {
                        next = false;
                    }
                }
            }
        }
    }
    if chunk_truncated {
        chunk_no += 1;
    }
    if k == 0 {
        while chunk_no <= n {
            cwrite(
                true,
                std::ptr::null(),
                0,
            );
            chunk_no += 1;
        }
    }
}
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
 