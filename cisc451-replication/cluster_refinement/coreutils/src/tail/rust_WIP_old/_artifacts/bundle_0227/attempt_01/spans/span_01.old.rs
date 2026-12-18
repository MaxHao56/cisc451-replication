unsafe extern "C" fn tail_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    let mut stats: stat = stat {
        st_dev: 0,
        st_ino: 0,
        st_mode: 0,
        st_nlink: 0,
        st_uid: 0,
        st_gid: 0,
        st_rdev: 0,
        __pad1: 0,
        st_size: 0,
        st_blksize: 0,
        __pad2: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 2],
    };
    if fstat(fd, &mut stats) != 0 {
        if 0 != 0 {
            error(
                0 as libc::c_int,
                *__errno_location(),
                gettext(b"cannot fstat %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            if 0 as libc::c_int != 0 as libc::c_int {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"cannot fstat %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"cannot fstat %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        return 0 as libc::c_int != 0;
    }
    if from_start {
        let mut t: libc::c_int = start_lines(pretty_filename, fd, n_lines, read_pos);
        if t != 0 {
            return t < 0 as libc::c_int;
        }
        *read_pos = (*read_pos as libc::c_ulong)
            .wrapping_add(
                dump_remainder(
                    0 as libc::c_int != 0,
                    pretty_filename,
                    fd,
                    18446744073709551615 as libc::c_ulong,
                ),
            ) as uintmax_t as uintmax_t;
    } else {
        let mut start_pos: off_t = -(1 as libc::c_int) as off_t;
        let mut end_pos: off_t = 0;
        if !presume_input_pipe
            && stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint
            && {
                start_pos = lseek(fd, 0 as libc::c_int as __off_t, 1 as libc::c_int);
                start_pos != -(1 as libc::c_int) as libc::c_long
            }
            && {
                end_pos = lseek(fd, 0 as libc::c_int as __off_t, 2 as libc::c_int);
                start_pos < end_pos
            }
        {
            *read_pos = end_pos as uintmax_t;
            if end_pos != 0 as libc::c_int as libc::c_long
                && !file_lines(
                    pretty_filename,
                    fd,
                    &mut stats,
                    n_lines,
                    start_pos,
                    end_pos,
                    read_pos,
                )
            {
                return 0 as libc::c_int != 0;
            }
        } else {
            if start_pos != -(1 as libc::c_int) as libc::c_long {
                xlseek(fd, start_pos, 0 as libc::c_int, pretty_filename);
            }
            return pipe_lines(pretty_filename, fd, n_lines, read_pos);
        }
    }
    return 1 as libc::c_int != 0;
}