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
                0,
                *__errno_location(),
                gettext(b"cannot fstat %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
        } else {
            let __errstatus: libc::c_int = 0;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"cannot fstat %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
        };
        return false;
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
                && xlseek(fd, n_bytes as off_t, 1, pretty_filename) >= 0
                || lseek(fd, n_bytes as __off_t, 1) != -(1 as libc::c_int) as libc::c_long)
        {
            *read_pos = (*read_pos).wrapping_add(n_bytes) as uintmax_t;
        } else {
            let mut t: libc::c_int = start_bytes(pretty_filename, fd, n_bytes, read_pos);
            if t != 0 {
                return t < 0;
            }
        }
        n_bytes = uintmax_t::max_value();
    } else {
        let mut end_pos: off_t = -1;
        let mut current_pos: off_t = -1;
        let mut copy_from_current_pos: bool = false;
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
                let mut smallish_size: off_t =
                    if 0 < stats.st_blksize
                        && (stats.st_blksize as libc::c_ulong)
                            <= (usize::max_value() as libc::c_ulong)
                                .wrapping_div(8)
                                .wrapping_add(1)
                    {
                        stats.st_blksize
                    } else {
                        512
                    } as off_t;
                copy_from_current_pos = smallish_size < end_pos;
            } else {
                current_pos = lseek(fd, (n_bytes as i64).wrapping_neg() as __off_t, 2);
                copy_from_current_pos = current_pos != -1;
                if copy_from_current_pos {
                    end_pos = (current_pos as u64).wrapping_add(n_bytes) as off_t;
                }
            }
        }
        if !copy_from_current_pos {
            return pipe_bytes(pretty_filename, fd, n_bytes, read_pos);
        }
        if current_pos == -1 {
            current_pos = xlseek(fd, 0, 1, pretty_filename);
        }
        if current_pos < end_pos {
            let mut bytes_remaining: off_t = end_pos - current_pos;
            if n_bytes < bytes_remaining as libc::c_ulong {
                current_pos = (end_pos as u64).wrapping_sub(n_bytes) as off_t;
                xlseek(fd, current_pos, 0, pretty_filename);
            }
        }
        *read_pos = current_pos as uintmax_t;
    }
    *read_pos = (*read_pos).wrapping_add(dump_remainder(
        false,
        pretty_filename,
        fd,
        n_bytes,
    )) as uintmax_t;
    true
}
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
 