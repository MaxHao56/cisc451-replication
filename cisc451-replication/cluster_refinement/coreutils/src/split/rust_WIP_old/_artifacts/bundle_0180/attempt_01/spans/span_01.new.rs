unsafe extern "C" fn bytes_split(
    mut n_bytes: intmax_t,
    mut rem_bytes: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut initial_read: ssize_t,
    mut max_files: intmax_t,
) {
    let mut new_file_flag: bool = true;
    let mut filter_ok: bool = true;
    let mut opened: intmax_t = 0;
    let mut to_write: intmax_t = n_bytes + (0 < rem_bytes) as intmax_t;
    let mut eof: bool = to_write == 0;
    while !eof {
        let mut n_read: ssize_t = 0;
        if initial_read >= 0 {
            n_read = initial_read;
            initial_read = -1;
            eof = n_read < bufsize as ssize_t;
        } else {
            if !filter_ok
                && lseek(0, to_write, 1) >= 0
            {
                to_write = n_bytes + ((opened + 1) < rem_bytes) as intmax_t;
                new_file_flag = true;
            }
            n_read = read(0, buf as *mut libc::c_void, bufsize as size_t) as ssize_t;
            if n_read < 0 {
                if false {
                    error(
                        1,
                        *__errno_location(),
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
                        *__errno_location(),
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
                        *__errno_location(),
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
            eof = n_read == 0;
        }
        let mut bp_out: *mut libc::c_char = buf;
        while to_write > 0 && to_write <= n_read {
            if filter_ok || new_file_flag {
                filter_ok = cwrite(new_file_flag, bp_out, to_write as idx_t);
            }
            opened += new_file_flag as intmax_t;
            new_file_flag = max_files == 0 || opened < max_files;
            if !filter_ok && !new_file_flag {
                n_read = 0;
                eof = true;
                break;
            } else {
                bp_out = bp_out.offset(to_write as isize);
                n_read -= to_write;
                to_write = n_bytes + (opened < rem_bytes) as intmax_t;
            }
        }
        if n_read <= 0 {
            continue;
        }
        if filter_ok || new_file_flag {
            filter_ok = cwrite(new_file_flag, bp_out, n_read as idx_t);
        }
        opened += new_file_flag as intmax_t;
        new_file_flag = false;
        if !filter_ok && opened == max_files {
            break;
        }
        to_write -= n_read;
    }
    while opened < max_files {
        cwrite(
            true,
            0 as *const libc::c_char,
            0 as idx_t,
        );
        opened += 1;
    };
}
unsafe extern "C" fn lines_split(
    mut n_lines: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) {
    let mut n_read: ssize_t = 0;
    let mut bp: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut bp_out: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut eob: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut new_file_flag: bool = 1 as libc::c_int != 0;
    let mut n: intmax_t = 0 as libc::c_int as intmax_t;
    loop {
        n_read = read(0 as libc::c_int, buf as *mut libc::c_void, bufsize as size_t);
        if n_read < 0 as libc::c_int as libc::c_long {
 