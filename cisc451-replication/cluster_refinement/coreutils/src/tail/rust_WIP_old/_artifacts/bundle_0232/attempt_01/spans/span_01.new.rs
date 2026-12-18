unsafe extern "C" fn parse_options(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
    mut n_units: *mut uintmax_t,
    mut header_mode: *mut header_mode,
    mut sleep_interval: *mut libc::c_double,
) {
    let mut c: libc::c_int = 0;
    loop {
        c = getopt_long(
            argc,
            argv,
            b"c:n:fFqs:vz0123456789\0" as *const u8 as *const libc::c_char,
            long_options.as_ptr(),
            0 as *mut libc::c_int,
        );
        if !(c != -(1 as libc::c_int)) {
            break;
        }
        let mut current_block_33: u64;
        match c {
            70 => {
                forever = 1 != 0;
                follow_mode = Follow_name;
                reopen_inaccessible_files = 1 != 0;
                current_block_33 = 4567019141635105728;
            }
            99 | 110 => {
                count_lines = c == 'n' as i32;
                if *optarg as libc::c_int == '+' as i32 {
                    from_start = 1 != 0;
                } else if *optarg as libc::c_int == '-' as i32 {
                    optarg = optarg.offset(1);
                }
                *n_units = xdectoumax(
                    optarg,
                    0 as libc::c_int as uintmax_t,
                    18446744073709551615,
                    b"bkKmMGTPEZYRQ0\0" as *const u8 as *const libc::c_char,
                    if count_lines as libc::c_int != 0 {
                        gettext(
                            b"invalid number of lines\0" as *const u8
                                as *const libc::c_char,
                        )
                    } else {
                        gettext(
                            b"invalid number of bytes\0" as *const u8
                                as *const libc::c_char,
                        )
                    },
                    0 as libc::c_int,
                );
                current_block_33 = 4567019141635105728;
            }
            102 | 260 => {
                forever = 1 != 0;
                if optarg.is_null() {
                    follow_mode = Follow_descriptor;
                } else {
                    follow_mode = follow_mode_map[__xargmatch_internal(
                        b"--follow\0" as *const u8 as *const libc::c_char,
                        optarg,
                        follow_mode_string.as_ptr(),
                        follow_mode_map.as_ptr() as *const libc::c_void,
                        ::core::mem::size_of::<Follow_mode>() as libc::c_ulong,
                        argmatch_die,
                        1 != 0,
                    ) as usize];
                }
                current_block_33 = 4567019141635105728;
            }
            256 => {
                reopen_inaccessible_files = 1 != 0;
                current_block_33 = 4567019141635105728;
            }
            257 => {
                max_n_unchanged_stats_between_opens = xdectoumax(
                    optarg,
                    0 as libc::c_int as uintmax_t,
                    18446744073709551615,
                    b"\0" as *const u8 as *const libc::c_char,
                    gettext(
                        b"invalid maximum number of unchanged stats between opens\0"
                            as *const u8 as *const libc::c_char,
                    ),
                    0 as libc::c_int,
                );
                current_block_33 = 4567019141635105728;
            }
            261 => {
                disable_inotify = 1 != 0;
                current_block_33 = 4567019141635105728;
            }
            258 => {
                if nbpids as libc::c_long == pids_alloc {
                    pids = xpalloc(
                        pids as *mut libc::c_void,
                        &mut pids_alloc,
                        1 as libc::c_int as idx_t,
                        if (2147483647 as libc::c_int as libc::c_long)
                            < 9223372036854775807 as libc::c_long
                        {
                            2147483647 as libc::c_int as libc::c_long
                        } else {
                            9223372036854775807 as libc::c_long
                        },
                        ::core::mem::size_of::<pid_t>() as libc::c_ulong as idx_t,
                    ) as *mut pid_t;
                }
                let fresh6 = nbpids;
                nbpids = nbpids + 1;
                *pids
                    .offset(
                        fresh6 as isize,
                    ) = xdectoumax(
                    optarg,
                    0 as libc::c_int as uintmax_t,
                    (if (0 as libc::c_int) < -(1 as libc::c_int) {
                        -(1 as libc::c_int)
                    } else {
                        (((1 as libc::c_int)
                            << (::core::mem::size_of::<pid_t>() as libc::c_ulong)
                                .wrapping_mul(8 as libc::c_int as libc::c_ulong)
                                .wrapping_sub(2 as libc::c_int as libc::c_ulong))
                            - 1 as libc::c_int) * 2 as libc::c_int + 1 as libc::c_int
                    }) as uintmax_t,
                    b"\0" as *const u8 as *const libc::c_char,
                    gettext(b"invalid PID\0" as *const u8 as *const libc::c_char),
                    0 as libc::c_int,
                ) as pid_t;
                current_block_33 = 4567019141635105728;
            }
            259 => {
                presume_input_pipe = 1 != 0;
                current_block_33 = 4567019141635105728;
            }
            113 => {
                *header_mode = never;
                current_block_33 = 4567019141635105728;
            }
            115 => {
                let mut s: libc::c_double = 0.;
                if xstrtod(
                    optarg,
                    0 as *mut *const libc::c_char,
                    &mut s,
                    Some(
                        cl_strtod
                            as unsafe extern "C" fn(
                                *const libc::c_char,
                                *mut *mut libc::c_char,
                            ) -> libc::c_double,
                    ),
                ) as libc::c_int != 0 && 0.0 <= s
                {
                } else {
                    error(
                        1,
                        0,
                        gettext(
                            b"invalid number of seconds: %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quote(optarg),
                    );
                }
                *sleep_interval = s;
                current_block_33 = 4567019141635105728;
            }
            118 => {
                *header_mode = always;
                current_block_33 = 4567019141635105728;
            }
            122 => {
                line_end = '\0' as i32 as libc::c_char;
                current_block_33 = 4567019141635105728;
            }
            -2 => {
                usage(0 as libc::c_int);
                current_block_33 = 4567019141635105728;
            }
            -3 => {
                version_etc(
                    stdout,
                    b"tail\0" as *const u8 as *const libc::c_char,
                    b"GNU coreutils\0" as *const u8 as *const libc::c_char,
                    Version,
                    proper_name_lite(
                        b"Paul Rubin\0" as *const u8 as *const libc::c_char,
                        b"Paul Rubin\0" as *const u8 as *const libc::c_char,
                    ),
                    proper_name_lite(
                        b"David MacKenzie\0" as *const u8 as *const libc::c_char,
                        b"David MacKenzie\0" as *const u8 as *const libc::c_char,
                    ),
                    proper_name_lite(
                        b"Ian Lance Taylor\0" as *const u8 as *const libc::c_char,
                        b"Ian Lance Taylor\0" as *const u8 as *const libc::c_char,
                    ),
                    proper_name_lite(
                        b"Jim Meyering\0" as *const u8 as *const libc::c_char,
                        b"Jim Meyering\0" as *const u8 as *const libc::c_char,
                    ),
                    0 as *mut libc::c_void as *mut libc::c_char,
                );
                exit(0 as libc::c_int);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                error(
                    1,
                    0,
                    gettext(
                        b"option used in invalid context -- %c\0" as *const u8
                            as *const libc::c_char,
                    ),
                    c,
                );
                current_block_33 = 17156019370052222107;
            }
            _ => {
                current_block_33 = 17156019370052222107;
            }
        }
        match current_block_33 {
            17156019370052222107 => {
                usage(1 as libc::c_int);
            }
            _ => {}
        }
    }
    if reopen_inaccessible_files {
        if !forever {
            reopen_inaccessible_files = 0 != 0;
            error(
                0,
                0,
                gettext(
                    b"warning: --retry ignored; --retry is useful only when following\0"
                        as *const u8 as *const libc::c_char,
                ),
            );
        } else if follow_mode as libc::c_uint
            == Follow_descriptor as libc::c_int as libc::c_uint
        {
            error(
                0,
                0,
                gettext(
                    b"warning: --retry only effective for the initial open\0"
                        as *const u8 as *const libc::c_char,
                ),
            );
        }
    }
    if nbpids != 0 && !forever {
        error(
            0,
            0,
            gettext(
                b"warning: PID ignored; --pid=PID is useful only when following\0"
                    as *const u8 as *const libc::c_char,
            ),
        );
    } else if nbpids != 0
        && kill(*pids.offset(0 as libc::c_int as isize), 0 as libc::c_int)
            != 0 as libc::c_int && *__errno_location() == 38 as libc::c_int
    {
        error(
            0,
            0,
            gettext(
                b"warning: --pid=PID is not supported on this system\0" as *const u8
                    as *const libc::c_char,
            ),
        );
        nbpids = 0 as libc::c_int;
        free(pids as *mut libc::c_void);
    }
}
unsafe extern "C" fn ignore_fifo_and_pipe(
    mut f: *mut File_spec,
    mut n_files: size_t,
) -> size_t {
    let mut n_viable: size_t = 0;
    let mut i: size_t = 0;
    while i < n_files {
        let file_spec = &mut *f.offset(i as isize);
        let is_a_fifo_or_pipe: bool = strcmp(
            file_spec.name,
            b"-\0" as *const u8 as *const libc::c_char,
        ) == 0
            && !file_spec.ignore
            && 0 <= file_spec.fd
            && (file_spec.mode & 0o170000 == 0o10000
                || false
                    && isapipe(file_spec.fd) != 0);
        if is_a_fifo_or_pipe {
            file_spec.fd = -1;
            file_spec.ignore = true;
        } else {
            n_viable = n_viable.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return n_viable;
}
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
 