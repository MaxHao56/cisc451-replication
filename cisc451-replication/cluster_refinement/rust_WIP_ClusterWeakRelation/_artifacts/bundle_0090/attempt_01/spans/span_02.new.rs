    let mut n: intmax_t = 0;
    loop {
        n_read = read(0, buf as *mut libc::c_void, bufsize as size_t) as ssize_t;
        if n_read < 0 {
            if 0 != 0 {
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
        bp_out = buf;
        bp = bp_out;
        eob = bp.offset(n_read as isize);
        *eob = eolchar as libc::c_char;
        loop {
            bp = rawmemchr(bp as *const libc::c_void, eolchar) as *mut libc::c_char;
            if bp == eob {
                if eob != bp_out {
                    let mut len: idx_t = eob.offset_from(bp_out) as libc::c_long as idx_t;
                    cwrite(new_file_flag, bp_out, len);
                    new_file_flag = false;
                }
                break;
            } else {
                bp = bp.offset(1);
                n += 1;
                if n >= n_lines {
                    cwrite(
                        new_file_flag,
                        bp_out,
                        bp.offset_from(bp_out) as libc::c_long as idx_t,
                    );
                    bp_out = bp;
                    new_file_flag = true;
                    n = 0;
                }
            }
        }
        if !(n_read != 0) {
            break;
        }
    };
}
unsafe extern "C" fn line_bytes_split(
    mut n_bytes: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) {
    let mut n_read: ssize_t = 0;
    let mut n_out: intmax_t = 0;
    let mut n_hold: idx_t = 0;
    let mut hold: *mut libc::c_char = core::ptr::null_mut();
    let mut hold_size: idx_t = 0;
    let mut split_line: bool = false;
    loop {
        n_read = read(0, buf as *mut libc::c_void, bufsize as size_t);
        if n_read < 0 {
            if 0 != 0 {
 