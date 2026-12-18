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
    let mut writers_dead: bool = 0 as libc::c_int != 0;
    last = n_files.wrapping_sub(1 as libc::c_int as libc::c_ulong);
    loop {
        let mut i: size_t = 0;
        let mut any_input: bool = 0 as libc::c_int != 0;
        let mut current_block_47: u64;
        i = 0 as libc::c_int as size_t;
        while i < n_files {
            let mut fd: libc::c_int = 0;
            let mut name: *const libc::c_char = 0 as *const libc::c_char;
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
                if (*f.offset(i as isize)).fd < 0 as libc::c_int {
                    recheck(&mut *f.offset(i as isize), blocking);
                } else {
                    fd = (*f.offset(i as isize)).fd;
                    name = pretty_name(&mut *f.offset(i as isize));
                    mode = (*f.offset(i as isize)).mode;
                    if (*f.offset(i as isize)).blocking != blocking as libc::c_int {
                        let mut old_flags: libc::c_int = rpl_fcntl(fd, 3 as libc::c_int);
                        let mut new_flags: libc::c_int = old_flags
                            | (if blocking as libc::c_int != 0 {
                                0 as libc::c_int
                            } else {
                                0o4000 as libc::c_int
                            });
                        if old_flags < 0 as libc::c_int
                            || new_flags != old_flags
                                && rpl_fcntl(fd, 4 as libc::c_int, new_flags)
                                    == -(1 as libc::c_int)
                        {
                            if !((*f.offset(i as isize)).mode
                                & 0o170000 as libc::c_int as libc::c_uint
                                == 0o100000 as libc::c_int as libc::c_uint
                                && *__errno_location() == 1 as libc::c_int)
                            {
                                if 0 != 0 {
                                    error(
                                        1 as libc::c_int,
                                        *__errno_location(),
                                        gettext(
                                            b"%s: cannot change nonblocking mode\0" as *const u8
                                                as *const libc::c_char,
                                        ),
                                        quotearg_n_style_colon(
                                            0 as libc::c_int,
                                            shell_escape_quoting_style,
                                            name,
                                        ),
                                    );
                                    if 1 as libc::c_int != 0 as libc::c_int {
                                        unreachable!();
                                    } else {};
                                } else {
                                    ({
                                        let __errstatus: libc::c_int = 1 as libc::c_int;
                                        error(
                                            __errstatus,
                                            *__errno_location(),
                                            gettext(
                                                b"%s: cannot change nonblocking mode\0" as *const u8
                                                    as *const libc::c_char,
                                            ),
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
                                        let __errstatus: libc::c_int = 1 as libc::c_int;
                                        error(
                                            __errstatus,
                                            *__errno_location(),
                                            gettext(
                                                b"%s: cannot change nonblocking mode\0" as *const u8
                                                    as *const libc::c_char,
                                            ),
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
                            }
                        } else {
                            (*f.offset(i as isize)).blocking = blocking as libc::c_int;
                        }
                    }
                    let mut read_unchanged: bool = 0 as libc::c_int != 0;
                    if (*f.offset(i as isize)).blocking == 0 {
                        if fstat(fd, &mut stats) != 0 as libc::c_int {
                            (*f.offset(i as isize)).fd = -(1 as libc::c_int);
                            (*f.offset(i as isize)).errnum = *__errno_location();
                            if 0 != 0 {
                                error(
                                    0 as libc::c_int,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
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
                                        *__errno_location(),
                                        b"%s\0" as *const u8 as *const libc::c_char,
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
                                        *__errno_location(),
                                        b"%s\0" as *const u8 as *const libc::c_char,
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
                            close(fd);
                            current_block_47 = 17778012151635330486;
                        } else {
                            if (*f.offset(i as isize)).mode == stats.st_mode
                                && (!(stats.st_mode
                                    & 0o170000 as libc::c_int as libc::c_uint
                                    == 0o100000 as libc::c_int as libc::c_uint)
                                    || (*f.offset(i as isize)).size == stats.st_size)
                                && timespec_cmp(
                                    (*f.offset(i as isize)).mtime,
                                    get_stat_mtime(&mut stats),
                                ) == 0 as libc::c_int
                            {
                                let ref mut fresh1 = (*f.offset(i as isize))
                                    .n_unchanged_stats;
                                let fresh2 = *fresh1;
                                *fresh1 = (*fresh1).wrapping_add(1);
                                if max_n_unchanged_stats_between_opens <= fresh2
                                    && follow_mode as libc::c_uint
                                        == Follow_name as libc::c_int as libc::c_uint
                                {
                                    recheck(
                                        &mut *f.offset(i as isize),
                                        (*f.offset(i as isize)).blocking != 0,
                                    );
                                    (*f.offset(i as isize))
                                        .n_unchanged_stats = 0 as libc::c_int as uintmax_t;
                                }
                                if fd != (*f.offset(i as isize)).fd
                                    || stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
                                        == 0o100000 as libc::c_int as libc::c_uint
                                    || (1 as libc::c_int as libc::c_ulong) < n_files
                                {
                                    current_block_47 = 17778012151635330486;
                                } else {
                                    read_unchanged = 1 as libc::c_int != 0;
                                    current_block_47 = 8693738493027456495;
                                }
                            } else {
                                current_block_47 = 8693738493027456495;
                            }
                            match current_block_47 {
                                17778012151635330486 => {}
                                _ => {
                                    if fd == (*f.offset(i as isize)).fd {} else {
                                        __assert_fail(
                                            b"fd == f[i].fd\0" as *const u8 as *const libc::c_char,
                                            b"tail.c\0" as *const u8 as *const libc::c_char,
                                            1258 as libc::c_int as libc::c_uint,
                                            (*::core::mem::transmute::<
                                                &[u8; 54],
                                                &[libc::c_char; 54],
                                            >(
                                                b"void tail_forever(struct File_spec *, size_t, double)\0",
                                            ))
                                                .as_ptr(),
                                        );
                                    }
                                    'c_14118: {
                                        if fd == (*f.offset(i as isize)).fd {} else {
                                            __assert_fail(
                                                b"fd == f[i].fd\0" as *const u8 as *const libc::c_char,
                                                b"tail.c\0" as *const u8 as *const libc::c_char,
                                                1258 as libc::c_int as libc::c_uint,
                                                (*::core::mem::transmute::<
                                                    &[u8; 54],
                                                    &[libc::c_char; 54],
                                                >(
                                                    b"void tail_forever(struct File_spec *, size_t, double)\0",
                                                ))
                                                    .as_ptr(),
                                            );
                                        }
                                    };
                                    (*f.offset(i as isize)).mtime = get_stat_mtime(&mut stats);
                                    (*f.offset(i as isize)).mode = stats.st_mode;
                                    if !read_unchanged {
                                        (*f.offset(i as isize))
                                            .n_unchanged_stats = 0 as libc::c_int as uintmax_t;
                                    }
                                    if mode & 0o170000 as libc::c_int as libc::c_uint
                                        == 0o100000 as libc::c_int as libc::c_uint
                                        && stats.st_size < (*f.offset(i as isize)).size
                                    {
                                        if 0 != 0 {
                                            error(
                                                0 as libc::c_int,
                                                0 as libc::c_int,
                                                gettext(
                                                    b"%s: file truncated\0" as *const u8 as *const libc::c_char,
                                                ),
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
                                                    gettext(
                                                        b"%s: file truncated\0" as *const u8 as *const libc::c_char,
                                                    ),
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
                                                    gettext(
                                                        b"%s: file truncated\0" as *const u8 as *const libc::c_char,
                                                    ),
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
                                        xlseek(
                                            fd,
                                            0 as libc::c_int as off_t,
                                            0 as libc::c_int,
                                            name,
                                        );
                                        (*f.offset(i as isize)).size = 0 as libc::c_int as off_t;
                                    }
                                    if i != last {
                                        if print_headers {
                                            write_header(name);
                                        }
                                        last = i;
                                    }
                                    current_block_47 = 3222590281903869779;
                                }
                            }
                        }
                    } else {
                        current_block_47 = 3222590281903869779;
                    }
                    match current_block_47 {
                        17778012151635330486 => {}
                        _ => {
                            let mut bytes_to_read: uintmax_t = 0;
                            if (*f.offset(i as isize)).blocking != 0 {
                                bytes_to_read = (18446744073709551615 as libc::c_ulong)
                                    .wrapping_sub(1 as libc::c_int as libc::c_ulong);
                            } else if mode & 0o170000 as libc::c_int as libc::c_uint
                                == 0o100000 as libc::c_int as libc::c_uint
                                && (*f.offset(i as isize)).remote as libc::c_int != 0
                            {
                                bytes_to_read = (stats.st_size
                                    - (*f.offset(i as isize)).size) as uintmax_t;
                            } else {
                                bytes_to_read = 18446744073709551615 as libc::c_ulong;
                            }
                            bytes_read = dump_remainder(
                                0 as libc::c_int != 0,
                                name,
                                fd,
                                bytes_to_read,
                            );
                            if read_unchanged as libc::c_int != 0 && bytes_read != 0 {
                                (*f.offset(i as isize))
                                    .n_unchanged_stats = 0 as libc::c_int as uintmax_t;
                            }
                            any_input = (any_input as libc::c_int
                                | (bytes_read != 0 as libc::c_int as libc::c_ulong)
                                    as libc::c_int) != 0;
                            let ref mut fresh3 = (*f.offset(i as isize)).size;
                            *fresh3 = (*fresh3 as libc::c_ulong).wrapping_add(bytes_read)
                                as off_t as off_t;
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
            i;
        }
        if !any_live_files(f, n_files) {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(b"no files remaining\0" as *const u8 as *const libc::c_char),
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
                        gettext(
                            b"no files remaining\0" as *const u8 as *const libc::c_char,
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
                        gettext(
                            b"no files remaining\0" as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
            break;
        } else {
            if (!any_input || blocking as libc::c_int != 0)
                && fflush_unlocked(stdout) != 0 as libc::c_int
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
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"cannot read realtime clock\0" as *const u8
                                as *const libc::c_char,
                        ),
                    );
                    if 1 as libc::c_int != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                } else {
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"cannot read realtime clock\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                    ({
                        let __errstatus: libc::c_int = 1 as libc::c_int;
                        error(
                            __errstatus,
                            *__errno_location(),
                            gettext(
                                b"cannot read realtime clock\0" as *const u8
                                    as *const libc::c_char,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
        }
    };
}