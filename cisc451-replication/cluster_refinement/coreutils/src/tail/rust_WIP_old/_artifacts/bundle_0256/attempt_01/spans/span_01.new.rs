unsafe extern "C" fn xlseek(
    fd: libc::c_int,
    offset: off_t,
    whence: libc::c_int,
    filename: *const libc::c_char,
) -> off_t {
    let new_offset = lseek(fd, offset, whence);
    let mut buf: [libc::c_char; 21] = [0; 21];
    let s: *mut libc::c_char;

    if new_offset >= 0 {
        return new_offset;
    }

    s = offtostr(offset, buf.as_mut_ptr());

    match whence {
        0 => {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"%s: cannot seek to offset %s\0" as *const u8
                        as *const libc::c_char,
                ),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    filename,
                ),
                s,
            );
        }
        1 => {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"%s: cannot seek to relative offset %s\0" as *const u8
                        as *const libc::c_char,
                ),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    filename,
                ),
                s,
            );
        }
        2 => {
            error(
                1,
                *__errno_location(),
                gettext(
                    b"%s: cannot seek to end-relative offset %s\0" as *const u8
                        as *const libc::c_char,
                ),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    filename,
                ),
                s,
            );
        }
        _ => {
            unreachable!();
        }
    }
    -1
}
unsafe extern "C" fn file_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut sb: *const stat,
    mut n_lines: uintmax_t,
    mut start_pos: off_t,
    mut end_pos: off_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    let mut buffer: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut bytes_read: size_t = 0;
    let mut bufsize: blksize_t = 8192;
    let mut pos: off_t = end_pos;
    let mut ok: bool = true;
    if n_lines == 0 {
        return true;
    }
    if (*sb).st_mode & 0o170000 == 0o100000 {} else {
        __assert_fail(
            b"((((sb->st_mode)) & 0170000) == (0100000))\0" as *const u8
                as *const libc::c_char,
            b"tail.c\0" as *const u8 as *const libc::c_char,
            543,
            (*::core::mem::transmute::<
                &[u8; 95],
                &[libc::c_char; 95],
            >(
                b"_Bool file_lines(const char *, int, const struct stat *, uintmax_t, off_t, off_t, uintmax_t *)\0",
            ))
                .as_ptr(),
        );
    }
    {
        if (*sb).st_mode & 0o170000 == 0o100000 {} else {
            __assert_fail(
                b"((((sb->st_mode)) & 0170000) == (0100000))\0" as *const u8
                    as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                543,
                (*::core::mem::transmute::<
                    &[u8; 95],
                    &[libc::c_char; 95],
                >(
                    b"_Bool file_lines(const char *, int, const struct stat *, uintmax_t, off_t, off_t, uintmax_t *)\0",
                ))
                    .as_ptr(),
            );
        }
    };
    if (*sb).st_size % page_size == 0 {
        bufsize = if 8192 > page_size {
            8192
        } else {
            page_size
        } as blksize_t;
    }
    buffer = xmalloc(bufsize as size_t) as *mut libc::c_char;
    bytes_read = ((pos - start_pos) % bufsize as libc::c_long) as size_t;
    if bytes_read == 0 {
        bytes_read = bufsize as size_t;
    }
    pos = (pos as libc::c_ulong).wrapping_sub(bytes_read) as off_t as off_t;
    xlseek(fd, pos, 0, pretty_filename);
    bytes_read = safe_read(fd, buffer as *mut libc::c_void, bytes_read);
    if bytes_read == (usize::MAX as u64) as size_t {
        if false {
            error(
                0,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            if false {
                unreachable!();
            }
        } else {
            ({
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
            });
            ({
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
            });
        };
        ok = false;
    } else {
        *read_pos = (pos as libc::c_ulong).wrapping_add(bytes_read);
        if bytes_read != 0
            && *buffer
                .offset(
                    bytes_read.wrapping_sub(1) as isize,
                ) as libc::c_int != line_end as libc::c_int
        {
            n_lines = n_lines.wrapping_sub(1);
        }
        's_79: loop {
            let mut n: size_t = bytes_read;
            while n != 0 {
                let mut nl: *const libc::c_char = 0 as *const libc::c_char;
                nl = memrchr(buffer as *const libc::c_void, line_end as libc::c_int, n)
                    as *const libc::c_char;
                if nl.is_null() {
                    break;
                }
                n = nl.offset_from(buffer) as libc::c_long as size_t;
                let fresh0 = n_lines;
                n_lines = n_lines.wrapping_sub(1);
                if fresh0 == 0 {
                    xwrite_stdout(
                        nl.offset(1 as isize),
                        bytes_read
                            .wrapping_sub(n.wrapping_add(1)),
                    );
                    *read_pos = (*read_pos as libc::c_ulong)
                        .wrapping_add(
                            dump_remainder(
                                false,
                                pretty_filename,
                                fd,
                                (end_pos as libc::c_ulong)
                                    .wrapping_sub(
                                        (pos as libc::c_ulong).wrapping_add(bytes_read),
                                    ),
 