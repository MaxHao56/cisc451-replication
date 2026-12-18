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
    let mut name: *const libc::c_char = std::ptr::null();
    if (*fspec).fd == -1 {
        return;
    }
    name = pretty_name(fspec);
    if fstat((*fspec).fd, &mut stats) != 0 {
        (*fspec).errnum = *__errno_location();
        close_fd((*fspec).fd, name);
        (*fspec).fd = -1;
        return;
    }
    if (*fspec).mode & 0o170000 as libc::c_uint == 0o100000 as libc::c_uint
        && stats.st_size < (*fspec).size
    {
        if false {
            error(
                0,
                0,
                gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    name,
                ),
            );
        } else {
            error(
                0,
                0,
                gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    name,
                ),
            );
            error(
                0,
                0,
                gettext(b"%s: file truncated\0" as *const u8 as *const libc::c_char),
                quotearg_n_style_colon(
                    0,
                    shell_escape_quoting_style,
                    name,
                ),
            );
        };
        xlseek((*fspec).fd, 0, 0, name);
        (*fspec).size = 0;
    } else if (*fspec).mode & 0o170000 as libc::c_uint == 0o100000 as libc::c_uint
        && stats.st_size == (*fspec).size
        && timespec_cmp((*fspec).mtime, get_stat_mtime(&mut stats)) == 0
    {
        return;
    }
    let mut want_header: bool = print_headers != 0 && fspec != *prev_fspec;
    let mut bytes_read: uintmax_t = dump_remainder(
        want_header,
        name,
        (*fspec).fd,
        u64::MAX,
    );
    (*fspec)
        .size = ((*fspec).size as u64).wrapping_add(bytes_read) as off_t;
    if bytes_read != 0 {
        *prev_fspec = fspec;
        if fflush_unlocked(stdout) != 0 {
            write_error();
        }
    }
}
unsafe extern "C" fn tail_forever_inotify(
    mut wd: libc::c_int,
    mut f: *mut File_spec,
    mut n_files: size_t,
    mut sleep_interval: libc::c_double,
    mut wd_to_namep: *mut *mut Hash_table,
) {
    let mut max_realloc: libc::c_uint = 3 as libc::c_int as libc::c_uint;
    let mut wd_to_name: *mut Hash_table = 0 as *mut Hash_table;
    let mut found_watchable_file: bool = false;
    let mut tailed_but_unwatchable: bool = false;
    let mut found_unwatchable_dir: bool = false;
    let mut no_inotify_resources: bool = false;
    let mut writers_dead: bool = false;
    let mut prev_fspec: *mut File_spec = 0 as *mut File_spec;
    let mut evlen: size_t = 0;
    let mut evbuf: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut evbuf_off: size_t = 0;
 