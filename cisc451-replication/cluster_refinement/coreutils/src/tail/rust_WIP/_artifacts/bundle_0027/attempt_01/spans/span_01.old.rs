unsafe extern "C" fn tail_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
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
        if !presume_input_pipe
            && n_bytes
                <= (if (0 as libc::c_int as off_t) < -(1 as libc::c_int) as off_t {
                    -(1 as libc::c_int) as off_t
                } else {
                    (((1 as libc::c_int as off_t)
                        << (::core::mem::size_of::<off_t>() as libc::c_ulong)
                            .wrapping_mul(8 as libc::c_int as libc::c_ulong)
                            .wrapping_sub(2 as libc::c_int as libc::c_ulong))
                        - 1 as libc::c_int as libc::c_long)
                        * 2 as libc::c_int as libc::c_long
                        + 1 as libc::c_int as libc::c_long
                }) as libc::c_ulong
            && (stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint
                && xlseek(fd, n_bytes as off_t, 1 as libc::c_int, pretty_filename)
                    >= 0 as libc::c_int as libc::c_long
                || lseek(fd, n_bytes as __off_t, 1 as libc::c_int)
                    != -(1 as libc::c_int) as libc::c_long)
        {
            *read_pos = (*read_pos as libc::c_ulong).wrapping_add(n_bytes) as uintmax_t
                as uintmax_t;
        } else {
            let mut t: libc::c_int = start_bytes(pretty_filename, fd, n_bytes, read_pos);
            if t != 0 {
                return t < 0 as libc::c_int;
            }
        }
        n_bytes = 18446744073709551615 as libc::c_ulong;
    } else {
        let mut end_pos: off_t = -(1 as libc::c_int) as off_t;
        let mut current_pos: off_t = -(1 as libc::c_int) as off_t;
        let mut copy_from_current_pos: bool = 0 as libc::c_int != 0;
        if !presume_input_pipe
            && n_bytes
                <= (if (0 as libc::c_int as off_t) < -(1 as libc::c_int) as off_t {
                    -(1 as libc::c_int) as off_t
                } else {
                    (((1 as libc::c_int as off_t)
                        << (::core::mem::size_of::<off_t>() as libc::c_ulong)
                            .wrapping_mul(8 as libc::c_int as libc::c_ulong)
                            .wrapping_sub(2 as libc::c_int as libc::c_ulong))
                        - 1 as libc::c_int as libc::c_long)
                        * 2 as libc::c_int as libc::c_long
                        + 1 as libc::c_int as libc::c_long
                }) as libc::c_ulong
        {
            if usable_st_size(&mut stats) {
                end_pos = stats.st_size;
                let mut smallish_size: off_t = (if (0 as libc::c_int) < stats.st_blksize
                    && stats.st_blksize as libc::c_ulong
                        <= (-(1 as libc::c_int) as size_t)
                            .wrapping_div(8 as libc::c_int as libc::c_ulong)
                            .wrapping_add(1 as libc::c_int as libc::c_ulong)
                {
                    stats.st_blksize
                } else {
                    512 as libc::c_int
                }) as off_t;
                copy_from_current_pos = smallish_size < end_pos;
            } else {
                current_pos = lseek(
                    fd,
                    n_bytes.wrapping_neg() as __off_t,
                    2 as libc::c_int,
                );
                copy_from_current_pos = current_pos
                    != -(1 as libc::c_int) as libc::c_long;
                if copy_from_current_pos {
                    end_pos = (current_pos as libc::c_ulong).wrapping_add(n_bytes)
                        as off_t;
                }
            }
        }
        if !copy_from_current_pos {
            return pipe_bytes(pretty_filename, fd, n_bytes, read_pos);
        }
        if current_pos == -(1 as libc::c_int) as libc::c_long {
            current_pos = xlseek(
                fd,
                0 as libc::c_int as off_t,
                1 as libc::c_int,
                pretty_filename,
            );
        }
        if current_pos < end_pos {
            let mut bytes_remaining: off_t = end_pos - current_pos;
            if n_bytes < bytes_remaining as libc::c_ulong {
                current_pos = (end_pos as libc::c_ulong).wrapping_sub(n_bytes) as off_t;
                xlseek(fd, current_pos, 0 as libc::c_int, pretty_filename);
            }
        }
        *read_pos = current_pos as uintmax_t;
    }
    *read_pos = (*read_pos as libc::c_ulong)
        .wrapping_add(
            dump_remainder(0 as libc::c_int != 0, pretty_filename, fd, n_bytes),
        ) as uintmax_t as uintmax_t;
    return 1 as libc::c_int != 0;
}