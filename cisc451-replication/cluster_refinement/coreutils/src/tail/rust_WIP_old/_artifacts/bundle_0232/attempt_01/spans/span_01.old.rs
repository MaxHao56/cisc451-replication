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
                forever = 1 as libc::c_int != 0;
                follow_mode = Follow_name;
                reopen_inaccessible_files = 1 as libc::c_int != 0;
                current_block_33 = 4567019141635105728;
            }
            99 | 110 => {
                count_lines = c == 'n' as i32;
                if *optarg as libc::c_int == '+' as i32 {
                    from_start = 1 as libc::c_int != 0;
                } else if *optarg as libc::c_int == '-' as i32 {
                    optarg = optarg.offset(1);
                    optarg;
                }
                *n_units = xdectoumax(
                    optarg,
                    0 as libc::c_int as uintmax_t,
                    18446744073709551615 as libc::c_ulong,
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
                forever = 1 as libc::c_int != 0;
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
                        1 as libc::c_int != 0,
                    ) as usize];
                }
                current_block_33 = 4567019141635105728;
            }
            256 => {
                reopen_inaccessible_files = 1 as libc::c_int != 0;
                current_block_33 = 4567019141635105728;
            }
            257 => {
                max_n_unchanged_stats_between_opens = xdectoumax(
                    optarg,
                    0 as libc::c_int as uintmax_t,
                    18446744073709551615 as libc::c_ulong,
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
                disable_inotify = 1 as libc::c_int != 0;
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
                presume_input_pipe = 1 as libc::c_int != 0;
                current_block_33 = 4567019141635105728;
            }
            113 => {
                *header_mode = never;
                current_block_33 = 4567019141635105728;
            }
            115 => {
                let mut s: libc::c_double = 0.;
                if !(xstrtod(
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
                ) as libc::c_int != 0 && 0 as libc::c_int as libc::c_double <= s)
                {
                    if 0 != 0 {
                        error(
                            1 as libc::c_int,
                            0 as libc::c_int,
                            gettext(
                                b"invalid number of seconds: %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quote(optarg),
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
                                    b"invalid number of seconds: %s\0" as *const u8
                                        as *const libc::c_char,
                                ),
                                quote(optarg),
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
                                    b"invalid number of seconds: %s\0" as *const u8
                                        as *const libc::c_char,
                                ),
                                quote(optarg),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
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
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"option used in invalid context -- %c\0" as *const u8
                                as *const libc::c_char,
                        ),
                        c,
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
                                b"option used in invalid context -- %c\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            c,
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
                                b"option used in invalid context -- %c\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            c,
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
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
            reopen_inaccessible_files = 0 as libc::c_int != 0;
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"warning: --retry ignored; --retry is useful only when following\0"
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
                            b"warning: --retry ignored; --retry is useful only when following\0"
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
                            b"warning: --retry ignored; --retry is useful only when following\0"
                                as *const u8 as *const libc::c_char,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        } else if follow_mode as libc::c_uint
            == Follow_descriptor as libc::c_int as libc::c_uint
        {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"warning: --retry only effective for the initial open\0"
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
                            b"warning: --retry only effective for the initial open\0"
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
                            b"warning: --retry only effective for the initial open\0"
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
    if nbpids != 0 && !forever {
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"warning: PID ignored; --pid=PID is useful only when following\0"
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
                        b"warning: PID ignored; --pid=PID is useful only when following\0"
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
                        b"warning: PID ignored; --pid=PID is useful only when following\0"
                            as *const u8 as *const libc::c_char,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    } else if nbpids != 0
        && kill(*pids.offset(0 as libc::c_int as isize), 0 as libc::c_int)
            != 0 as libc::c_int && *__errno_location() == 38 as libc::c_int
    {
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"warning: --pid=PID is not supported on this system\0" as *const u8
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
                    0 as libc::c_int,
                    gettext(
                        b"warning: --pid=PID is not supported on this system\0"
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
                        b"warning: --pid=PID is not supported on this system\0"
                            as *const u8 as *const libc::c_char,
                    ),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        nbpids = 0 as libc::c_int;
        free(pids as *mut libc::c_void);
    }
}