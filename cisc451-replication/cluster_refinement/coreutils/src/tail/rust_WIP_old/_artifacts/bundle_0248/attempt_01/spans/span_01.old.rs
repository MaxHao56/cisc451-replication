unsafe extern "C" fn check_fspec(
    mut fspec: *mut File_spec,
    mut prev_fspec: *mut *mut File_spec,
) {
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
    let mut name: *const libc::c_char = 0 as *const libc::c_char;
    if (*fspec).fd == -(1 as libc::c_int) {
        return;
    }
    name = pretty_name(fspec);
    if fstat((*fspec).fd, &mut stats) != 0 as libc::c_int {
        (*fspec).errnum = *__errno_location();
        close_fd((*fspec).fd, name);
        (*fspec).fd = -(1 as libc::c_int);
        return;
    }
    if (*fspec).mode & 0o170000 as libc::c_int as libc::c_uint
        == 0o100000 as libc::c_int as libc::c_uint && stats.st_size < (*fspec).size
    {
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                quotearg_n_style_colon(
                    0 as libc::c_int,
                    shell_escape_quoting_style,
                    name,
                ),
            );
            if 0 as libc::c_int != 0 as libc::c_int {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    0 as libc::c_int,
                    gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        name,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    0 as libc::c_int,
                    gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        name,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        xlseek((*fspec).fd, 0 as libc::c_int as off_t, 0 as libc::c_int, name);
        (*fspec).size = 0 as libc::c_int as off_t;
    } else if (*fspec).mode & 0o170000 as libc::c_int as libc::c_uint
        == 0o100000 as libc::c_int as libc::c_uint && stats.st_size == (*fspec).size
        && timespec_cmp((*fspec).mtime, get_stat_mtime(&mut stats)) == 0 as libc::c_int
    {
        return
    }
    let mut want_header: bool = print_headers as libc::c_int != 0
        && fspec != *prev_fspec;
    let mut bytes_read: uintmax_t = dump_remainder(
        want_header,
        name,
        (*fspec).fd,
        18446744073709551615 as libc::c_ulong,
    );
    (*fspec)
        .size = ((*fspec).size as libc::c_ulong).wrapping_add(bytes_read) as off_t
        as off_t;
    if bytes_read != 0 {
        *prev_fspec = fspec;
        if fflush_unlocked(stdout) != 0 as libc::c_int {
            write_error();
        }
    }
}