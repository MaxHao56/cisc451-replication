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
        bp_out = buf;
        bp = bp_out;
        eob = bp.offset(n_read as isize);
        *eob = eolchar as libc::c_char;
        loop {
            bp = rawmemchr(bp as *const libc::c_void, eolchar) as *mut libc::c_char;
            if bp == eob {
                if eob != bp_out {
                    let mut len: idx_t = eob.offset_from(bp_out) as libc::c_long;
                    cwrite(new_file_flag, bp_out, len);
                    new_file_flag = 0 as libc::c_int != 0;
                }
                break;
            } else {
                bp = bp.offset(1);
                bp;
                n += 1;
                if n >= n_lines {
                    cwrite(
                        new_file_flag,
                        bp_out,
                        bp.offset_from(bp_out) as libc::c_long,
                    );
                    bp_out = bp;
                    new_file_flag = 1 as libc::c_int != 0;
                    n = 0 as libc::c_int as intmax_t;
                }
            }
        }
        if !(n_read != 0) {
            break;
        }
    };
}