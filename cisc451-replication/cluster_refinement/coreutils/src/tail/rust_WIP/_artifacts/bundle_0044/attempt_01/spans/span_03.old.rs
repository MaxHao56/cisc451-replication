unsafe fn main_0(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
) -> libc::c_int {
    let mut header_mode: header_mode = multiple_files;
    let mut ok: bool = 1 as libc::c_int != 0;
    let mut n_units: uintmax_t = 10 as libc::c_int as uintmax_t;
    let mut n_files: size_t = 0;
    let mut file: *mut *mut libc::c_char = 0 as *mut *mut libc::c_char;
    let mut F: *mut File_spec = 0 as *mut File_spec;
    let mut i: size_t = 0;
    let mut obsolete_option: bool = false;
    let mut sleep_interval: libc::c_double = 1.0f64;
    set_program_name(*argv.offset(0 as libc::c_int as isize));
    setlocale(6 as libc::c_int, b"\0" as *const u8 as *const libc::c_char);
    bindtextdomain(
        b"coreutils\0" as *const u8 as *const libc::c_char,
        b"/usr/local/share/locale\0" as *const u8 as *const libc::c_char,
    );
    textdomain(b"coreutils\0" as *const u8 as *const libc::c_char);
    atexit(Some(close_stdout as unsafe extern "C" fn() -> ()));
    page_size = getpagesize() as idx_t;
    have_read_stdin = 0 as libc::c_int != 0;
    count_lines = 1 as libc::c_int != 0;
    print_headers = 0 as libc::c_int != 0;
    from_start = print_headers;
    forever = from_start;
    line_end = '\n' as i32 as libc::c_char;
    obsolete_option = parse_obsolete_option(argc, argv, &mut n_units);
    argc -= obsolete_option as libc::c_int;
    argv = argv.offset(obsolete_option as libc::c_int as isize);
    parse_options(argc, argv, &mut n_units, &mut header_mode, &mut sleep_interval);
    if from_start {
        if n_units != 0 {
            n_units = n_units.wrapping_sub(1);
            n_units;
        }
    }
    if optind < argc {
        n_files = (argc - optind) as size_t;
        file = argv.offset(optind as isize);
    } else {
        static mut dummy_stdin: *mut libc::c_char = b"-\0" as *const u8
            as *const libc::c_char as *mut libc::c_char;
        n_files = 1 as libc::c_int as size_t;
        file = &mut dummy_stdin;
    }
    let mut found_hyphen: bool = 0 as libc::c_int != 0;
    i = 0 as libc::c_int as size_t;
    while i < n_files {
        if strcmp(*file.offset(i as isize), b"-\0" as *const u8 as *const libc::c_char)
            == 0 as libc::c_int
        {
            found_hyphen = 1 as libc::c_int != 0;
        }
        i = i.wrapping_add(1);
        i;
    }
    if found_hyphen as libc::c_int != 0
        && follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint
    {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"cannot follow %s by name\0" as *const u8 as *const libc::c_char,
                ),
                quotearg_style(
                    shell_escape_always_quoting_style,
                    b"-\0" as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"cannot follow %s by name\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(
                        shell_escape_always_quoting_style,
                        b"-\0" as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"cannot follow %s by name\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(
                        shell_escape_always_quoting_style,
                        b"-\0" as *const u8 as *const libc::c_char,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    }
    if forever as libc::c_int != 0 && found_hyphen as libc::c_int != 0 {
        let mut in_stat: stat = stat {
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
        let mut blocking_stdin: bool = false;
        blocking_stdin = nbpids == 0
            && follow_mode as libc::c_uint
                == Follow_descriptor as libc::c_int as libc::c_uint
            && n_files == 1 as libc::c_int as libc::c_ulong
            && fstat(0 as libc::c_int, &mut in_stat) == 0
            && !(in_stat.st_mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o100000 as libc::c_int as libc::c_uint);
        if !blocking_stdin && isatty(0 as libc::c_int) != 0 {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"warning: following standard input indefinitely is ineffective\0"
                            as *const u8 as *const libc::c_char,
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
                            b"warning: following standard input indefinitely is ineffective\0"
                                as *const u8 as *const libc::c_char,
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
                            b"warning: following standard input indefinitely is ineffective\0"
                                as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
    }
    if n_units == 0 && !forever && !from_start {
        return 0 as libc::c_int;
    }
    F = xnmalloc(n_files, ::core::mem::size_of::<File_spec>() as libc::c_ulong)
        as *mut File_spec;
    i = 0 as libc::c_int as size_t;
    while i < n_files {
        let ref mut fresh7 = (*F.offset(i as isize)).name;
        *fresh7 = *file.offset(i as isize);
        i = i.wrapping_add(1);
        i;
    }
    if header_mode as libc::c_uint == always as libc::c_int as libc::c_uint
        || header_mode as libc::c_uint == multiple_files as libc::c_int as libc::c_uint
            && n_files > 1 as libc::c_int as libc::c_ulong
    {
        print_headers = 1 as libc::c_int != 0;
    }
    xset_binary_mode(1 as libc::c_int, 0 as libc::c_int);
    i = 0 as libc::c_int as size_t;
    while i < n_files {
        ok = (ok as libc::c_int
            & tail_file(&mut *F.offset(i as isize), n_units) as libc::c_int) != 0;
        i = i.wrapping_add(1);
        i;
    }
    if forever as libc::c_int != 0 && ignore_fifo_and_pipe(F, n_files) != 0 {
        let mut out_stat: stat = stat {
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
        if fstat(1 as libc::c_int, &mut out_stat) < 0 as libc::c_int {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    gettext(b"standard output\0" as *const u8 as *const libc::c_char),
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
                        gettext(b"standard output\0" as *const u8 as *const libc::c_char),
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
                        gettext(b"standard output\0" as *const u8 as *const libc::c_char),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        monitor_output = out_stat.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o10000 as libc::c_int as libc::c_uint
            || 1 as libc::c_int != 1 as libc::c_int && isapipe(1 as libc::c_int) != 0;
        if !disable_inotify
            && (tailable_stdin(F, n_files) as libc::c_int != 0
                || any_remote_file(F, n_files) as libc::c_int != 0
                || !any_non_remote_file(F, n_files)
                || any_symlinks(F, n_files) as libc::c_int != 0
                || any_non_regular_fifo(F, n_files) as libc::c_int != 0
                || !ok
                    && follow_mode as libc::c_uint
                        == Follow_descriptor as libc::c_int as libc::c_uint)
        {
            disable_inotify = 1 as libc::c_int != 0;
        }
        if !disable_inotify {
            let mut wd: libc::c_int = inotify_init();
            if 0 as libc::c_int <= wd {
                if fflush_unlocked(stdout) != 0 as libc::c_int {
                    write_error();
                }
                let mut ht: *mut Hash_table = 0 as *mut Hash_table;
                tail_forever_inotify(wd, F, n_files, sleep_interval, &mut ht);
                hash_free(ht);
                close(wd);
                *__errno_location() = 0 as libc::c_int;
            }
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    *__errno_location(),
                    gettext(
                        b"inotify cannot be used, reverting to polling\0" as *const u8
                            as *const libc::c_char,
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
                        gettext(
                            b"inotify cannot be used, reverting to polling\0"
                                as *const u8 as *const libc::c_char,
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
                            b"inotify cannot be used, reverting to polling\0"
                                as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        disable_inotify = 1 as libc::c_int != 0;
        tail_forever(F, n_files, sleep_interval);
    }
    if have_read_stdin as libc::c_int != 0 && close(0 as libc::c_int) < 0 as libc::c_int
    {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                *__errno_location(),
                b"-\0" as *const u8 as *const libc::c_char,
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
                    b"-\0" as *const u8 as *const libc::c_char,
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
                    b"-\0" as *const u8 as *const libc::c_char,
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    }
    exit(if ok as libc::c_int != 0 { 0 as libc::c_int } else { 1 as libc::c_int });
}