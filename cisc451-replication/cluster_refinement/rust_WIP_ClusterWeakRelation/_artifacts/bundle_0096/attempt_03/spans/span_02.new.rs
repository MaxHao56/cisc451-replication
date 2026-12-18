unsafe fn cwrite(
    mut new_file_flag: bool,
    mut bp: *const libc::c_char,
    mut bytes: idx_t,
) -> bool {
    if new_file_flag {
        if bp.is_null() && bytes == 0 && elide_empty_files != 0 {
            return true;
        }
        closeout(std::ptr::null_mut(), output_desc, filter_pid, outfile);
        next_file_name();
        output_desc = create(outfile);
        if output_desc < 0 {
            if false {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        outfile,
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
                        outfile,
                    ),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
    }
    if full_write(output_desc, bp as *const libc::c_void, bytes as size_t)
        == bytes as libc::c_ulong
    {
        return true;
    } else {
        if !ignorable(*__errno_location()) {
            if false {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        outfile,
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
                        outfile,
                    ),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
        return false;
    };
}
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
        if 0 <= initial_read {
            n_read = initial_read;
            initial_read = -1;
            eof = n_read < bufsize as ssize_t;
        } else {
            if !filter_ok
                && 0 <= lseek(0, to_write, 1)
            {
                to_write = n_bytes + ((opened + 1) < rem_bytes) as intmax_t;
                new_file_flag = true;
            }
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
 