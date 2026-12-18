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
    let mut len: size_t = 0;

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
        inotify_wd_mask |=
            (0x4 as libc::c_int | 0x400 as libc::c_int | 0x800 as libc::c_int) as libc::c_uint;
    }

    let mut i: size_t = 0;
    while i < n_files {
        if !(*f.offset(i as isize)).ignore {
            let fnlen: size_t = strlen((*f.offset(i as isize)).name);
            if evlen < fnlen {
                evlen = fnlen;
            }

            (*f.offset(i as isize)).wd = -(1 as libc::c_int);

            if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint {
                let dirlen: size_t = dir_len((*f.offset(i as isize)).name);
                let mut prev: libc::c_char = *((*f.offset(i as isize)).name).offset(dirlen as isize);
                (*f.offset(i as isize)).basename_start =
                    (last_component((*f.offset(i as isize)).name)).offset_from((*f.offset(i as isize)).name)
                        as libc::c_long as size_t;
                *((*f.offset(i as isize)).name).offset(dirlen as isize) = '\0' as i32 as libc::c_char;

                (*f.offset(i as isize)).parent_wd = inotify_add_watch(
                    wd,
                    if dirlen != 0 {
                        (*f.offset(i as isize)).name as *const libc::c_char
                    } else {
                        b".\0" as *const u8 as *const libc::c_char
                    },
                    (0x100 as libc::c_int | 0x200 as libc::c_int | 0x80 as libc::c_int
                        | 0x4 as libc::c_int | 0x400 as libc::c_int) as uint32_t,
                );
                *((*f.offset(i as isize)).name).offset(dirlen as isize) = prev;

                if (*f.offset(i as isize)).parent_wd < 0 as libc::c_int {
                    if *__errno_location() != 28 as libc::c_int {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"cannot watch parent directory of %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                (*f.offset(i as isize)).name,
                            ),
                        );
                    } else {
                        error(
                            0 as libc::c_int,
                            0 as libc::c_int,
                            gettext(
                                b"inotify resources exhausted\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                    }
                    found_unwatchable_dir = true;
                    break;
                }
            }

            (*f.offset(i as isize)).wd = inotify_add_watch(
                wd,
                (*f.offset(i as isize)).name,
                inotify_wd_mask,
            );

            if (*f.offset(i as isize)).wd < 0 as libc::c_int {
                if (*f.offset(i as isize)).fd != -(1 as libc::c_int) {
                    tailed_but_unwatchable = true;
                }

                if *__errno_location() == 28 as libc::c_int
                    || *__errno_location() == 12 as libc::c_int
                {
                    no_inotify_resources = true;
                    error(
                        0 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"inotify resources exhausted\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    break;
                } else if *__errno_location() != (*f.offset(i as isize)).errnum {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"cannot watch %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            (*f.offset(i as isize)).name,
                        ),
                    );
                }
            } else {
                if (hash_insert(
                    wd_to_name,
                    &mut *f.offset(i as isize) as *mut File_spec as *const libc::c_void,
                ))
                    .is_null()
                {
                    xalloc_die();
                }
                found_watchable_file = true;
            }
        }
        i = i.wrapping_add(1);
    }

    if no_inotify_resources || found_unwatchable_dir
        || follow_mode as libc::c_uint == Follow_descriptor as libc::c_int as libc::c_uint
            && tailed_but_unwatchable
    {
        return;
    }

    if follow_mode as libc::c_uint == Follow_descriptor as libc::c_int as libc::c_uint
        && !found_watchable_file
    {
        exit(1 as libc::c_int);
    }

    prev_fspec = &mut *f.offset(n_files.wrapping_sub(1) as isize) as *mut File_spec;

    i = 0;
    while i < n_files {
        if !(*f.offset(i as isize)).ignore {
            if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint {
                recheck(&mut *f.offset(i as isize), false);
            } else if (*f.offset(i as isize)).fd != -(1 as libc::c_int) {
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

                if stat((*f.offset(i as isize)).name, &mut stats) == 0 as libc::c_int
                    && ((*f.offset(i as isize)).dev != stats.st_dev
                        || (*f.offset(i as isize)).ino != stats.st_ino)
                {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"%s was replaced\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            pretty_name(&mut *f.offset(i as isize)),
                        ),
                    );
                    return;
                }
            }
            check_fspec(&mut *f.offset(i as isize), &mut prev_fspec);
        }
        i = i.wrapping_add(1);
    }

    evlen = (evlen as libc::c_ulong)
        .wrapping_add(
            (::core::mem::size_of::<inotify_event>() as libc::c_ulong).wrapping_add(1),
        ) as size_t;
    evbuf = xmalloc(evlen) as *mut libc::c_char;

    loop {
        let mut fspec: *mut File_spec = 0 as *mut File_spec;
        let mut ev: *mut inotify_event = 0 as *mut inotify_event;
        let mut void_ev: *mut libc::c_void = 0 as *mut libc::c_void;

        if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint
            && !reopen_inaccessible_files
            && hash_get_n_entries(wd_to_name) == 0
        {
            error(
                1 as libc::c_int,
                0 as libc::c_int,
                gettext(b"no files remaining\0" as *const u8 as *const libc::c_char),
            );
        }

        if len <= evbuf_off {
            let mut file_change: libc::c_int = 0;
            let mut pfd: [pollfd; 2] = [pollfd {
                fd: 0,
                events: 0,
                revents: 0,
            }; 2];

            loop {
                let mut delay: libc::c_int = -(1 as libc::c_int);

                if nbpids != 0 {
                    if writers_dead {
                        exit(0 as libc::c_int);
                    }

                    writers_dead = writers_are_dead();

                    if writers_dead || sleep_interval <= 0.0 {
                        delay = 0;
                    } else if sleep_interval
                        < (2147483647 as libc::c_int / 1000 as libc::c_int - 1) as libc::c_double
                    {
                        let ddelay: libc::c_double = sleep_interval * 1000.0;
                        delay = ddelay as libc::c_int;
                        delay += (delay as libc::c_double) < ddelay as libc::c_int;
                    }
                }

                pfd[0].fd = wd;
                pfd[0].events = 0x1 as libc::c_int as libc::c_short;
                pfd[1].fd = 1 as libc::c_int;
                pfd[1].revents = 0 as libc::c_int as libc::c_short;
                pfd[1].events = pfd[1].revents;

                file_change = poll(
                    pfd.as_mut_ptr(),
                    (monitor_output as libc::c_int + 1) as nfds_t,
                    delay,
                );

                if file_change != 0 {
                    break;
                }
            }

            if file_change < 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    gettext(
                        b"error waiting for inotify and output events\0" as *const u8
                            as *const libc::c_char,
                    ),
                );
            }

            if pfd[1].revents != 0 {
                die_pipe();
            }

            len = safe_read(wd, evbuf as *mut libc::c_void, evlen);
            evbuf_off = 0;

            if (len == 0
                || (len == -(1 as libc::c_int) as size_t && *__errno_location() == 22 as libc::c_int))
                && {
                    let fresh4 = max_realloc;
                    max_realloc = max_realloc.wrapping_sub(1);
                    fresh4 != 0
                }
            {
                len = 0;
                evlen = (evlen as libc::c_ulong).wrapping_mul(2) as size_t;
                evbuf = xrealloc(evbuf as *mut libc::c_void, evlen) as *mut libc::c_char;
                continue;
            } else if len == 0 || len == -(1 as libc::c_int) as size_t {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    gettext(
                        b"error reading inotify event\0" as *const u8 as *const libc::c_char,
                    ),
                );
            }
        }

        void_ev = evbuf.offset(evbuf_off as isize) as *mut libc::c_void;
        ev = void_ev as *mut inotify_event;
        evbuf_off = (evbuf_off as libc::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<inotify_event>() as libc::c_ulong).wrapping_add((*ev).len as libc::c_ulong),
            ) as size_t;

        if (*ev).mask & 0x400 as libc::c_int as libc::c_uint != 0 && (*ev).len == 0 {
            i = 0;
            while i < n_files {
                if (*ev).wd == (*f.offset(i as isize)).parent_wd {
                    error(
                        0 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"directory containing watched file was removed\0"
                                as *const u8 as *const libc::c_char,
                        ),
                    );
                    return;
                }
                i = i.wrapping_add(1);
            }
        }

        if (*ev).len != 0 {
            let mut j: size_t = 0;
            j = 0;
            while j < n_files {
                if (*f.offset(j as isize)).parent_wd == (*ev).wd
                    && strcmp(
                        ((*ev).name).as_mut_ptr(),
                        ((*f.offset(j as isize)).name).offset((*f.offset(j as isize)).basename_start as isize),
                    ) == 0
                {
                    break;
                }
                j = j.wrapping_add(1);
            }

            if j == n_files {
                continue;
            }

            fspec = &mut *f.offset(j as isize) as *mut File_spec;
            let mut new_wd: libc::c_int = -(1 as libc::c_int);
            let deleting: bool = (*ev).mask & 0x200 as libc::c_int as libc::c_uint != 0;

            if !deleting {
                new_wd = inotify_add_watch(
                    wd,
                    (*f.offset(j as isize)).name,
                    inotify_wd_mask,
                );
            }

            if !deleting && new_wd < 0 {
                if *__errno_location() == 28 as libc::c_int
                    || *__errno_location() == 12 as libc::c_int
                {
                    error(
                        0 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"inotify resources exhausted\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    return;
                } else {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"cannot watch %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            (*f.offset(j as isize)).name,
                        ),
                    );
                }
            }

            let mut new_watch: bool = false;
            new_watch = !deleting && ((*fspec).wd < 0 || new_wd != (*fspec).wd);

            if new_watch {
                if 0 <= (*fspec).wd {
                    inotify_rm_watch(wd, (*fspec).wd);
                    hash_remove(wd_to_name, fspec as *const libc::c_void);
                }

                (*fspec).wd = new_wd;

                if new_wd == -(1 as libc::c_int) {
                    continue;
                }

                let mut prev_0: *mut File_spec =
                    hash_remove(wd_to_name, fspec as *const libc::c_void) as *mut File_spec;

                if !prev_0.is_null() && prev_0 != fspec {
                    if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint {
                        recheck(prev_0, false);
                    }
                    (*prev_0).wd = -(1 as libc::c_int);
                    close_fd((*prev_0).fd, pretty_name(prev_0));
                }

                if (hash_insert(wd_to_name, fspec as *const libc::c_void)).is_null() {
                    xalloc_die();
                }
            }

            if follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint {
                recheck(fspec, false);
            }
        } else {
            let mut key: File_spec = File_spec {
                name: 0 as *mut libc::c_char,
                size: 0,
                mtime: timespec { tv_sec: 0, tv_nsec: 0 },
                dev: 0,
                ino: 0,
                mode: 0,
                ignore: false,
                remote: false,
                tailable: false,
                fd: 0,
                errnum: 0,
                blocking: 0,
                wd: 0,
                parent_wd: 0,
                basename_start: 0,
                n_unchanged_stats: 0,
            };
            key.wd = (*ev).wd;
            fspec = hash_lookup(
                wd_to_name,
                &mut key as *mut File_spec as *const libc::c_void,
            ) as *mut File_spec;
        }

        if fspec.is_null() {
            continue;
        }

        if (*ev).mask
            & (0x4 as libc::c_int | 0x200 as libc::c_int | 0x400 as libc::c_int
                | 0x800 as libc::c_int) as libc::c_uint != 0
        {
            if (*ev).mask & 0x400 as libc::c_int as libc::c_uint != 0 {
                inotify_rm_watch(wd, (*fspec).wd);
                hash_remove(wd_to_name, fspec as *const libc::c_void);
            }
            recheck(fspec, false);
        } else {
            check_fspec(fspec, &mut prev_fspec);
        }
    }
}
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
        } else {
            let __errstatus: libc::c_int = 0 as libc::c_int;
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
        let mut t: libc::c_int = start_lines(pretty_filename, fd, n_lines, read_pos);
        if t != 0 {
            return t < 0;
        }
        *read_pos = (*read_pos).wrapping_add(dump_remainder(
            false,
            pretty_filename,
            fd,
            uintmax_t::MAX,
        ));
    } else {
        let mut start_pos: off_t = -1;
        let mut end_pos: off_t = 0;
        if !presume_input_pipe
            && stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint
            && {
                start_pos = lseek(fd, 0, 1);
                start_pos != -1
            }
            && {
                end_pos = lseek(fd, 0, 2);
                start_pos < end_pos
            }
        {
            *read_pos = end_pos as uintmax_t;
            if end_pos != 0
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
                return false;
            }
        } else {
            if start_pos != -1 {
                xlseek(fd, start_pos, 0, pretty_filename);
            }
            return pipe_lines(pretty_filename, fd, n_lines, read_pos);
        }
    }
    return true;
}
unsafe extern "C" fn tail(
    filename: *const libc::c_char,
    fd: libc::c_int,
    n_units: uintmax_t,
    read_pos: *mut uintmax_t,
) -> bool {
    *read_pos = 0 as libc::c_int as uintmax_t;
    if count_lines {
        tail_lines(filename, fd, n_units, read_pos)
    } else {
        tail_bytes(filename, fd, n_units, read_pos)
    }
}
unsafe extern "C" fn tail_file(mut f: *mut File_spec, mut n_units: uintmax_t) -> bool {
    let mut fd: libc::c_int = 0;
    let mut ok: bool = false;
    let mut is_stdin: bool = strcmp(
        (*f).name,
        b"-\0" as *const u8 as *const libc::c_char,
    ) == 0 as libc::c_int;
    if is_stdin {
        have_read_stdin = 1 as libc::c_int != 0;
        fd = 0 as libc::c_int;
        xset_binary_mode(0 as libc::c_int, 0 as libc::c_int);
    } else {
        fd = open_safer((*f).name, 0 as libc::c_int | 0 as libc::c_int);
    }
    (*f)
        .tailable = !(reopen_inaccessible_files as libc::c_int != 0
        && fd == -(1 as libc::c_int));
    if fd == -(1 as libc::c_int) {
        if forever {
            (*f).fd = -(1 as libc::c_int);
            (*f).errnum = *__errno_location();
            (*f).ignore = !reopen_inaccessible_files;
            (*f).ino = 0 as libc::c_int as ino_t;
            (*f).dev = 0 as libc::c_int as dev_t;
        }
        if 0 != 0 {
            error(
                0 as libc::c_int,
                *__errno_location(),
                gettext(
                    b"cannot open %s for reading\0" as *const u8 as *const libc::c_char,
                ),
                quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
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
                    gettext(
                        b"cannot open %s for reading\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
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
                    gettext(
                        b"cannot open %s for reading\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        ok = 0 as libc::c_int != 0;
    } else {
        let mut read_pos: uintmax_t = 0;
        if print_headers {
            write_header(pretty_name(f));
        }
        ok = tail(pretty_name(f), fd, n_units, &mut read_pos);
        if forever {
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
            (*f).errnum = ok as libc::c_int - 1 as libc::c_int;
            if fstat(fd, &mut stats) < 0 as libc::c_int {
                ok = 0 as libc::c_int != 0;
                (*f).errnum = *__errno_location();
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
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
                            gettext(
                                b"error reading %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                pretty_name(f),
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
                            *__errno_location(),
                            gettext(
                                b"error reading %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quotearg_style(
                                shell_escape_always_quoting_style,
                                pretty_name(f),
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            } else if !(stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint
                || stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                    == 0o10000 as libc::c_int as libc::c_uint
                || stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                    == 0o140000 as libc::c_int as libc::c_uint
                || stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                    == 0o20000 as libc::c_int as libc::c_uint)
            {
                ok = 0 as libc::c_int != 0;
                (*f).errnum = -(1 as libc::c_int);
                (*f).tailable = 0 as libc::c_int != 0;
                (*f).ignore = !reopen_inaccessible_files;
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"%s: cannot follow end of this type of file%s\0"
 