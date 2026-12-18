unsafe extern "C" fn tail_file(mut f: *mut File_spec, mut n_units: uintmax_t) -> bool {
    let mut fd: libc::c_int = 0;
    let mut ok: bool = false;
    let mut is_stdin: bool = strcmp(
        (*f).name,
        b"-\0" as *const u8 as *const libc::c_char,
    ) == 0 as libc::c_int;
    if is_stdin {
        have_read_stdin = 1 != 0;
        fd = 0;
        xset_binary_mode(0, 0);
    } else {
        fd = open_safer((*f).name, 0 | 0);
    }
    (*f).tailable = if reopen_inaccessible_files == 0 || fd != -1 { true } else { false };
    if fd == -1 {
        if forever {
            (*f).fd = -1;
            (*f).errnum = *__errno_location();
            (*f).ignore = !reopen_inaccessible_files;
            (*f).ino = 0 as libc::c_int as ino_t;
            (*f).dev = 0 as libc::c_int as dev_t;
        }
        if false {
            error(
                0,
                *__errno_location(),
                gettext(
                    b"cannot open %s for reading\0" as *const u8 as *const libc::c_char,
                ),
                quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
            );
            if false {
                unreachable!();
            }
        } else {
            ({
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"cannot open %s for reading\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
            ({
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(
                        b"cannot open %s for reading\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
        };
        ok = false;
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
            (*f).errnum = ok as libc::c_int - 1;
            if fstat(fd, &mut stats) < 0 {
                ok = false;
                (*f).errnum = *__errno_location();
                if false {
                    error(
                        0,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    );
                    if false {
                        unreachable!();
                    }
                } else {
                    ({
                        let __errstatus: libc::c_int = 0;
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
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                    ({
                        let __errstatus: libc::c_int = 0;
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
                        if __errstatus != 0 {
                            unreachable!();
                        }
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
                ok = false;
                (*f).errnum = -1;
                (*f).tailable = false;
                (*f).ignore = !reopen_inaccessible_files;
                if false {
                    error(
                        0,
                        0,
                        gettext(
                            b"%s: cannot follow end of this type of file%s\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            pretty_name(f),
                        ),
                        if (*f).ignore as libc::c_int != 0 {
                            gettext(
                                b"; giving up on this name\0" as *const u8
                                    as *const libc::c_char,
                            ) as *const libc::c_char
                        } else {
                            b"\0" as *const u8 as *const libc::c_char
                        },
                    );
                    if false {
                        unreachable!();
                    }
                } else {
                    ({
                        let __errstatus: libc::c_int = 0;
                        error(
                            __errstatus,
                            0,
                            gettext(
                                b"%s: cannot follow end of this type of file%s\0"
                                    as *const u8 as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0,
                                shell_escape_quoting_style,
                                pretty_name(f),
                            ),
                            if (*f).ignore as libc::c_int != 0 {
                                gettext(
                                    b"; giving up on this name\0" as *const u8
                                        as *const libc::c_char,
                                ) as *const libc::c_char
                            } else {
                                b"\0" as *const u8 as *const libc::c_char
                            },
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                    ({
                        let __errstatus: libc::c_int = 0;
                        error(
                            __errstatus,
                            0,
                            gettext(
                                b"%s: cannot follow end of this type of file%s\0"
                                    as *const u8 as *const libc::c_char,
                            ),
                            quotearg_n_style_colon(
                                0,
                                shell_escape_quoting_style,
                                pretty_name(f),
                            ),
                            if (*f).ignore as libc::c_int != 0 {
                                gettext(
                                    b"; giving up on this name\0" as *const u8
                                        as *const libc::c_char,
                                ) as *const libc::c_char
                            } else {
                                b"\0" as *const u8 as *const libc::c_char
                            },
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
            }
            if !ok {
                (*f).ignore = !reopen_inaccessible_files;
                close_fd(fd, pretty_name(f));
                (*f).fd = -1;
            } else {
                record_open_fd(
                    f,
                    fd,
                    read_pos as off_t,
                    &mut stats,
                    if is_stdin as libc::c_int != 0 {
                        -1
                    } else {
                        1
                    },
                );
                (*f).remote = fremote(fd, pretty_name(f));
            }
        } else if !is_stdin && close(fd) != 0 {
            if false {
                error(
                    0,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if false {
                    unreachable!();
                }
            } else {
                ({
                    let __errstatus: libc::c_int = 0;
                    error(
                        __errstatus,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
                ({
                    let __errstatus: libc::c_int = 0;
                    error(
                        __errstatus,
                        *__errno_location(),
                        gettext(
                            b"error reading %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
            };
            ok = false;
        }
    }
    return ok;
}
unsafe extern "C" fn parse_obsolete_option(
    mut argc: libc::c_int,
    mut argv: *const *mut libc::c_char,
    mut n_units: *mut uintmax_t,
) -> bool {
    let mut p: *const libc::c_char = 0 as *const libc::c_char;
    let mut n_string: *const libc::c_char = 0 as *const libc::c_char;
    let mut n_string_end: *const libc::c_char = 0 as *const libc::c_char;
    let mut default_count: libc::c_int = 10 as libc::c_int;
 