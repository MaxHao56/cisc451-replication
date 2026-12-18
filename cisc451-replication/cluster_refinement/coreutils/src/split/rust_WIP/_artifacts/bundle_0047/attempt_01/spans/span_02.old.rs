unsafe extern "C" fn line_bytes_split(
    mut n_bytes: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) {
    let mut n_read: ssize_t = 0;
    let mut n_out: intmax_t = 0 as libc::c_int as intmax_t;
    let mut n_hold: idx_t = 0 as libc::c_int as idx_t;
    let mut hold: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut hold_size: idx_t = 0 as libc::c_int as idx_t;
    let mut split_line: bool = 0 as libc::c_int != 0;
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
        let mut n_left: idx_t = n_read;
        let mut sob: *mut libc::c_char = buf;
        while n_left != 0 {
            let mut split_rest: idx_t = 0 as libc::c_int as idx_t;
            let mut eoc: *mut libc::c_char = 0 as *mut libc::c_char;
            let mut eol: *mut libc::c_char = 0 as *mut libc::c_char;
            if n_bytes - n_out - n_hold <= n_left {
                split_rest = n_bytes - n_out - n_hold;
                eoc = sob
                    .offset(split_rest as isize)
                    .offset(-(1 as libc::c_int as isize));
                eol = memrchr(sob as *const libc::c_void, eolchar, split_rest as size_t)
                    as *mut libc::c_char;
            } else {
                eol = memrchr(sob as *const libc::c_void, eolchar, n_left as size_t)
                    as *mut libc::c_char;
            }
            if n_hold != 0 && !(eol.is_null() && n_out != 0) {
                cwrite(n_out == 0 as libc::c_int as libc::c_long, hold, n_hold);
                n_out += n_hold;
                n_hold = 0 as libc::c_int as idx_t;
            }
            if !eol.is_null() {
                split_line = 1 as libc::c_int != 0;
                let mut n_write: idx_t = eol.offset_from(sob) as libc::c_long
                    + 1 as libc::c_int as libc::c_long;
                cwrite(n_out == 0 as libc::c_int as libc::c_long, sob, n_write);
                n_out += n_write;
                n_left -= n_write;
                sob = sob.offset(n_write as isize);
                if !eoc.is_null() {
                    split_rest -= n_write;
                }
            }
            if n_left != 0 && !split_line {
                let mut n_write_0: idx_t = if !eoc.is_null() {
                    split_rest
                } else {
                    n_left
                };
                cwrite(n_out == 0 as libc::c_int as libc::c_long, sob, n_write_0);
                n_out += n_write_0;
                n_left -= n_write_0;
                sob = sob.offset(n_write_0 as isize);
                if !eoc.is_null() {
                    split_rest -= n_write_0;
                }
            }
            if !eoc.is_null() && split_rest != 0 || eoc.is_null() && n_left != 0 {
                let mut n_buf: idx_t = if !eoc.is_null() { split_rest } else { n_left };
                if hold_size - n_hold < n_buf {
                    hold = xpalloc(
                        hold as *mut libc::c_void,
                        &mut hold_size,
                        n_buf - (hold_size - n_hold),
                        -(1 as libc::c_int) as ptrdiff_t,
                        ::core::mem::size_of::<libc::c_char>() as libc::c_ulong as idx_t,
                    ) as *mut libc::c_char;
                }
                memcpy(
                    hold.offset(n_hold as isize) as *mut libc::c_void,
                    sob as *const libc::c_void,
                    n_buf as libc::c_ulong,
                );
                n_hold += n_buf;
                n_left -= n_buf;
                sob = sob.offset(n_buf as isize);
            }
            if !eoc.is_null() {
                n_out = 0 as libc::c_int as intmax_t;
                split_line = 0 as libc::c_int != 0;
            }
        }
        if !(n_read != 0) {
            break;
        }
    }
    if n_hold != 0 {
        cwrite(n_out == 0 as libc::c_int as libc::c_long, hold, n_hold);
    }
    free(hold as *mut libc::c_void);
}