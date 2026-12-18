unsafe extern "C" fn bytes_split(
    mut n_bytes: intmax_t,
    mut rem_bytes: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut max_files: intmax_t,
) {
    let mut new_file_flag: bool = 1 as libc::c_int != 0;
    let mut filter_ok: bool = 1 as libc::c_int != 0;
    let mut opened: intmax_t = 0 as libc::c_int as intmax_t;
    let mut to_write: intmax_t = n_bytes
        + ((0 as libc::c_int as libc::c_long) < rem_bytes) as libc::c_int
            as libc::c_long;
    let mut eof: bool = to_write == 0;
    while !eof {
        let mut n_read: ssize_t = 0;
        if 0 as libc::c_int as libc::c_long <= initial_read {
            n_read = initial_read;
            initial_read = -(1 as libc::c_int) as ssize_t;
            eof = n_read < bufsize;
        } else {
            if !filter_ok
                && 0 as libc::c_int as libc::c_long
                    <= lseek(0 as libc::c_int, to_write, 1 as libc::c_int)
            {
                to_write = n_bytes
                    + ((opened + 1 as libc::c_int as libc::c_long) < rem_bytes)
                        as libc::c_int as libc::c_long;
                new_file_flag = 1 as libc::c_int != 0;
            }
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
            eof = n_read == 0 as libc::c_int as libc::c_long;
        }
        let mut bp_out: *mut libc::c_char = buf;
        while (0 as libc::c_int as libc::c_long) < to_write && to_write <= n_read {
            if filter_ok as libc::c_int != 0 || new_file_flag as libc::c_int != 0 {
                filter_ok = cwrite(new_file_flag, bp_out, to_write);
            }
            opened += new_file_flag as libc::c_long;
            new_file_flag = max_files == 0 || opened < max_files;
            if !filter_ok && !new_file_flag {
                n_read = 0 as libc::c_int as ssize_t;
                eof = 1 as libc::c_int != 0;
                break;
            } else {
                bp_out = bp_out.offset(to_write as isize);
                n_read -= to_write;
                to_write = n_bytes + (opened < rem_bytes) as libc::c_int as libc::c_long;
            }
        }
        if !((0 as libc::c_int as libc::c_long) < n_read) {
            continue;
        }
        if filter_ok as libc::c_int != 0 || new_file_flag as libc::c_int != 0 {
            filter_ok = cwrite(new_file_flag, bp_out, n_read);
        }
        opened += new_file_flag as libc::c_long;
        new_file_flag = 0 as libc::c_int != 0;
        if !filter_ok && opened == max_files {
            break;
        }
        to_write -= n_read;
    }
    loop {
        let fresh16 = opened;
        opened = opened + 1;
        if !(fresh16 < max_files) {
            break;
        }
        cwrite(
            1 as libc::c_int != 0,
            0 as *const libc::c_char,
            0 as libc::c_int as idx_t,
        );
    };
}