unsafe extern "C" fn start_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> libc::c_int {
    if n_lines == 0 {
        return 0;
    }

    loop {
        let mut buffer: [libc::c_char; 8192] = [0; 8192];
        let mut bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192 as size_t,
        );

        if bytes_read == 0 {
            return -1;
        }

        if bytes_read == (usize::MAX as uintmax_t) as size_t {
            if 0 != 0 {
                error(
                    0,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if 0 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            }
            return 1;
        }

        let mut buffer_end: *mut libc::c_char = buffer.as_mut_ptr().add(bytes_read as usize);
        *read_pos = (*read_pos).wrapping_add(bytes_read as uintmax_t);

        let mut p: *mut libc::c_char = buffer.as_mut_ptr();
        loop {
            p = memchr(
                p as *const libc::c_void,
                line_end as libc::c_int,
                buffer_end.offset_from(p) as libc::c_long as libc::c_ulong,
            ) as *mut libc::c_char;

            if p.is_null() {
                break;
            }

            p = p.add(1);
            n_lines = n_lines.wrapping_sub(1);

            if n_lines == 0 {
                if p < buffer_end {
                    xwrite_stdout(
                        p,
                        buffer_end.offset_from(p) as libc::c_long as size_t,
                    );
                }
                return 0;
            }
        }
    }
}
unsafe extern "C" fn fremote(
    mut fd: libc::c_int,
    mut name: *const libc::c_char,
) -> bool {
    let mut remote: bool = 1 as libc::c_int != 0;
    let mut buf: statfs = statfs {
        f_type: 0,
        f_bsize: 0,
        f_blocks: 0,
        f_bfree: 0,
 