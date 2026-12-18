unsafe extern "C" fn tail_forever(
    mut f: *mut File_spec,
    mut n_files: size_t,
    mut sleep_interval: libc::c_double,
) {
    let mut blocking: bool = nbpids == 0
        && follow_mode as libc::c_uint
            == Follow_descriptor as libc::c_int as libc::c_uint
        && n_files == 1 as libc::c_int as libc::c_ulong
        && (*f.offset(0 as libc::c_int as isize)).fd != -(1 as libc::c_int)
        && !((*f.offset(0 as libc::c_int as isize)).mode
            & 0o170000 as libc::c_int as libc::c_uint
            == 0o100000 as libc::c_int as libc::c_uint);
    let mut last: size_t = 0;
    let mut writers_dead: bool = false;
    last = n_files.wrapping_sub(1);
    loop {
        let mut i: size_t = 0;
        let mut any_input: bool = false;
        i = 0;
        while i < n_files {
            let mut fd: libc::c_int = 0;
            let mut name: *const libc::c_char = std::ptr::null();
            let mut mode: mode_t = 0;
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
            let mut bytes_read: uintmax_t = 0;
            if !(*f.offset(i as isize)).ignore {
                if (*f.offset(i as isize)).fd < 0 {
                    recheck(&mut *f.offset(i as isize), blocking);
                } else {
                    fd = (*f.offset(i as isize)).fd;
                    name = pretty_name(&mut *f.offset(i as isize));
                    mode = (*f.offset(i as isize)).mode;
                    if (*f.offset(i as isize)).blocking != blocking as libc::c_int {
                        let mut old_flags: libc::c_int = rpl_fcntl(fd, 3);
                        let mut new_flags: libc::c_int = old_flags
                            | if blocking {
                                0
                            } else {
                                0o4000
                            };
                        if old_flags < 0
                            || new_flags != old_flags
                                && rpl_fcntl(fd, 4, new_flags) == -(1 as libc::c_int)
                        {
                            if !((*f.offset(i as isize)).mode
                                & 0o170000 as libc::c_int as libc::c_uint
                                == 0o100000 as libc::c_int as libc::c_uint
                                && *__errno_location() == 1)
                            {
                                error(
                                    1,
                                    *__errno_location(),
                                    gettext(
                                        b"%s: cannot change nonblocking mode\0" as *const u8
                                            as *const libc::c_char,
                                    ),
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        name,
                                    ),
                                );
                            }
                        } else {
                            (*f.offset(i as isize)).blocking = blocking as libc::c_int;
                        }
                    }
                    let mut read_unchanged: bool = false;
                    if (*f.offset(i as isize)).blocking == 0 {
                        if fstat(fd, &mut stats) != 0 {
                            (*f.offset(i as isize)).fd = -(1 as libc::c_int);
                            (*f.offset(i as isize)).errnum = *__errno_location();
                            error(
                                0,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0,
                                    shell_escape_quoting_style,
                                    name,
                                ),
                            );
                            close(fd);
                        } else {
                            if (*f.offset(i as isize)).mode == stats.st_mode
                                && (!(stats.st_mode
                                    & 0o170000 as libc::c_int as libc::c_uint
                                    == 0o100000 as libc::c_int as libc::c_uint)
                                    || (*f.offset(i as isize)).size == stats.st_size)
                                && timespec_cmp(
                                    (*f.offset(i as isize)).mtime,
                                    get_stat_mtime(&mut stats),
                                ) == 0
                            {
                                (*f.offset(i as isize)).n_unchanged_stats = (*f.offset(i as isize)).n_unchanged_stats.wrapping_add(1);
                                if max_n_unchanged_stats_between_opens <= (*f.offset(i as isize)).n_unchanged_stats
                                    && follow_mode as libc::c_uint
                                        == Follow_name as libc::c_int as libc::c_uint
                                {
                                    recheck(
                                        &mut *f.offset(i as isize),
                                        (*f.offset(i as isize)).blocking != 0,
                                    );
                                    (*f.offset(i as isize))
                                        .n_unchanged_stats = 0;
                                }
                                if fd != (*f.offset(i as isize)).fd
                                    || stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                                        == 0o100000 as libc::c_int as libc::c_uint
                                    || (1 as libc::c_int as libc::c_ulong) < n_files
                                {
                                } else {
                                    read_unchanged = true;
                                }
                            } else {
                                if fd == (*f.offset(i as isize)).fd {} else {
                                    __assert_fail(
                                        b"fd == f[i].fd\0" as *const u8 as *const libc::c_char,
                                        b"tail.c\0" as *const u8 as *const libc::c_char,
                                        1258,
                                        (*::core::mem::transmute::<
                                            &[u8; 54],
                                            &[libc::c_char; 54],
                                        >(
                                            b"void tail_forever(struct File_spec *, size_t, double)\0",
                                        ))
                                            .as_ptr(),
                                    );
                                }
                                (*f.offset(i as isize)).mtime = get_stat_mtime(&mut stats);
                                (*f.offset(i as isize)).mode = stats.st_mode;
                                if !read_unchanged {
                                    (*f.offset(i as isize))
                                        .n_unchanged_stats = 0;
                                }
                                if mode & 0o170000 as libc::c_int as libc::c_uint
                                    == 0o100000 as libc::c_int as libc::c_uint
                                    && stats.st_size < (*f.offset(i as isize)).size
                                {
                                    error(
                                        0,
                                        0,
                                        gettext(
                                            b"%s: file truncated\0" as *const u8 as *const libc::c_char,
                                        ),
                                        quotearg_n_style_colon(
                                            0,
                                            shell_escape_quoting_style,
                                            name,
                                        ),
                                    );
                                    xlseek(
                                        fd,
                                        0,
                                        0,
                                        name,
                                    );
                                    (*f.offset(i as isize)).size = 0;
                                }
                                if i != last {
                                    if print_headers {
                                        write_header(name);
                                    }
                                    last = i;
                                }
                            }
                        }
                    }
                    let mut bytes_to_read: uintmax_t = 0;
                    if (*f.offset(i as isize)).blocking != 0 {
                        bytes_to_read = uintmax_t::MAX.wrapping_sub(1);
                    } else if mode & 0o170000 as libc::c_int as libc::c_uint
                        == 0o100000 as libc::c_int as libc::c_uint
                        && (*f.offset(i as isize)).remote as libc::c_int != 0
                    {
                        bytes_to_read = (stats.st_size
                            - (*f.offset(i as isize)).size) as uintmax_t;
                    } else {
                        bytes_to_read = uintmax_t::MAX;
                    }
                    bytes_read = dump_remainder(
                        false,
                        name,
                        fd,
                        bytes_to_read,
                    );
                    if read_unchanged {
                        (*f.offset(i as isize))
                            .n_unchanged_stats = 0;
                    }
                    any_input = any_input || (bytes_read != 0);
                    (*f.offset(i as isize)).size = ((*f.offset(i as isize)).size as libc::c_ulong).wrapping_add(bytes_read)
                        as off_t as off_t;
                }
            }
            i = i.wrapping_add(1);
        }
        if !any_live_files(f, n_files) {
            error(
                0,
                0,
                gettext(b"no files remaining\0" as *const u8 as *const libc::c_char),
            );
            break;
        } else {
            if (!any_input || blocking)
                && fflush_unlocked(stdout) != 0
            {
                write_error();
            }
            check_output_alive();
            if any_input {
                continue;
            }
            if writers_dead {
                break;
            }
            writers_dead = writers_are_dead();
            if !writers_dead && xnanosleep(sleep_interval) != 0 {
                error(
                    1,
                    *__errno_location(),
                    gettext(
                        b"cannot read realtime clock\0" as *const u8
                            as *const libc::c_char,
                    ),
                );
            }
        }
    };
}
unsafe extern "C" fn any_remote_file(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    for i in 0..n_files {
        if (*f.offset(i as isize)).fd >= 0 && (*f.offset(i as isize)).remote {
            return true;
        }
    }
    false
}
unsafe extern "C" fn any_non_remote_file(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    for i in 0..n_files {
        if (*f.offset(i as isize)).fd >= 0 && !(*f.offset(i as isize)).remote {
            return true;
        }
    }
    false
}
unsafe extern "C" fn any_symlinks(mut f: *const File_spec, mut n_files: size_t) -> bool {
    let mut st: stat = stat {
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

    for i in 0..n_files {
        if lstat((*f.offset(i as isize)).name, &mut st) == 0
            && st.st_mode & 0o170000 == 0o120000
        {
            return true;
        }
    }
    false
}
unsafe extern "C" fn any_non_regular_fifo(f: *const File_spec, n_files: size_t) -> bool {
    for i in 0..n_files {
        let file = &*f.offset(i as isize);
        if 0 <= file.fd
            && file.mode & 0o170000 != 0o100000
            && file.mode & 0o170000 != 0o10000
        {
            return true;
        }
    }
    false
}
unsafe extern "C" fn tailable_stdin(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    let mut i: size_t = 0;
    while i < n_files {
        if !(*f.offset(i as isize)).ignore
            && strcmp(
                (*f.offset(i as isize)).name,
                b"-\0" as *const u8 as *const libc::c_char,
            ) == 0
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}
unsafe extern "C" fn wd_hasher(
    entry: *const libc::c_void,
    tabsize: size_t,
) -> size_t {
    let spec: *const File_spec = entry as *const File_spec;
    ((*spec).wd as libc::c_ulong).wrapping_rem(tabsize)
}
unsafe extern "C" fn wd_comparator(e1: *const libc::c_void, e2: *const libc::c_void) -> bool {
    let spec1: *const File_spec = e1 as *const File_spec;
    let spec2: *const File_spec = e2 as *const File_spec;
    (*spec1).wd == (*spec2).wd
}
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
unsafe extern "C" fn tail_forever_inotify(
    mut wd: libc::c_int,
    mut f: *mut File_spec,
    mut n_files: size_t,
    mut sleep_interval: libc::c_double,
    mut wd_to_namep: *mut *mut Hash_table,
) {
    let mut max_realloc: libc::c_uint = 3 as libc::c_int as libc::c_uint;
    let mut wd_to_name: *mut Hash_table = 0 as *mut Hash_table;
    let mut found_watchable_file: bool = 0 as libc::c_int != 0;
    let mut tailed_but_unwatchable: bool = 0 as libc::c_int != 0;
    let mut found_unwatchable_dir: bool = 0 as libc::c_int != 0;
    let mut no_inotify_resources: bool = 0 as libc::c_int != 0;
    let mut writers_dead: bool = 0 as libc::c_int != 0;
    let mut prev_fspec: *mut File_spec = 0 as *mut File_spec;
    let mut evlen: size_t = 0 as libc::c_int as size_t;
    let mut evbuf: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut evbuf_off: size_t = 0 as libc::c_int as size_t;
    let mut len: size_t = 0 as libc::c_int as size_t;
    wd_to_name = hash_initialize(
        n_files,
        0 as *const Hash_tuning,
        Some(wd_hasher as unsafe extern "C" fn(*const libc::c_void, size_t) -> size_t),
        Some(
            wd_comparator
                as unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> bool,
        ),
        None,
    );
    if wd_to_name.is_null() {
        xalloc_die();
    }
    *wd_to_namep = wd_to_name;
    let mut inotify_wd_mask: uint32_t = 0x2 as libc::c_int as uint32_t;
    if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint {
        inotify_wd_mask
            |= (0x4 as libc::c_int | 0x400 as libc::c_int | 0x800 as libc::c_int)
 