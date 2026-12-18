unsafe extern "C" fn recheck(mut f: *mut File_spec, mut blocking: bool) {
    let mut new_stats: stat = stat {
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
    let mut ok: bool = 1 as libc::c_int != 0;
    let mut is_stdin: bool = strcmp(
        (*f).name,
        b"-\0" as *const u8 as *const libc::c_char,
    ) == 0 as libc::c_int;
    let mut was_tailable: bool = (*f).tailable;
    let mut prev_errnum: libc::c_int = (*f).errnum;
    let mut new_file: bool = false;
    let mut fd: libc::c_int = if is_stdin as libc::c_int != 0 {
        0 as libc::c_int
    } else {
        open_safer(
            (*f).name,
            0 as libc::c_int
                | (if blocking as libc::c_int != 0 {
                    0 as libc::c_int
                } else {
                    0o4000 as libc::c_int
                }),
        )
    };
    if valid_file_spec(f) {} else {
        __assert_fail(
            b"valid_file_spec (f)\0" as *const u8 as *const libc::c_char,
            b"tail.c\0" as *const u8 as *const libc::c_char,
            987 as libc::c_int as libc::c_uint,
            (*::core::mem::transmute::<
                &[u8; 40],
                &[libc::c_char; 40],
            >(b"void recheck(struct File_spec *, _Bool)\0"))
                .as_ptr(),
        );
    }
    'c_13353: {
        if valid_file_spec(f) {} else {
            __assert_fail(
                b"valid_file_spec (f)\0" as *const u8 as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                987 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 40],
                    &[libc::c_char; 40],
                >(b"void recheck(struct File_spec *, _Bool)\0"))
                    .as_ptr(),
            );
        }
    };
    (*f)
        .tailable = !(reopen_inaccessible_files as libc::c_int != 0
        && fd == -(1 as libc::c_int));
    if !disable_inotify && lstat((*f).name, &mut new_stats) == 0
        && new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o120000 as libc::c_int as libc::c_uint
    {
        ok = 0 as libc::c_int != 0;
        (*f).errnum = -(1 as libc::c_int);
        (*f).ignore = 1 as libc::c_int != 0;
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"%s has been replaced with an untailable symbolic link\0"
                        as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced with an untailable symbolic link\0"
                            as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced with an untailable symbolic link\0"
                            as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    } else if fd == -(1 as libc::c_int) || fstat(fd, &mut new_stats) < 0 as libc::c_int {
        ok = 0 as libc::c_int != 0;
        (*f).errnum = *__errno_location();
        if !(*f).tailable {
            if was_tailable {
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        (*f).errnum,
                        gettext(
                            b"%s has become inaccessible\0" as *const u8
                                as *const libc::c_char,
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
                            (*f).errnum,
                            gettext(
                                b"%s has become inaccessible\0" as *const u8
                                    as *const libc::c_char,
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
                            (*f).errnum,
                            gettext(
                                b"%s has become inaccessible\0" as *const u8
                                    as *const libc::c_char,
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
            }
        } else if prev_errnum != *__errno_location() {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        pretty_name(f),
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            pretty_name(f),
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
    } else if !(new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
        == 0o100000 as libc::c_int as libc::c_uint
        || new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o10000 as libc::c_int as libc::c_uint
        || new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o140000 as libc::c_int as libc::c_uint
        || new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o20000 as libc::c_int as libc::c_uint)
    {
        ok = 0 as libc::c_int != 0;
        (*f).errnum = -(1 as libc::c_int);
        (*f).tailable = 0 as libc::c_int != 0;
        (*f)
            .ignore = !(reopen_inaccessible_files as libc::c_int != 0
            && follow_mode as libc::c_uint
                == Follow_name as libc::c_int as libc::c_uint);
        if was_tailable as libc::c_int != 0 || prev_errnum != (*f).errnum {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced with an untailable file%s\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    if (*f).ignore as libc::c_int != 0 {
                        gettext(
                            b"; giving up on this name\0" as *const u8
                                as *const libc::c_char,
                        ) as *const libc::c_char
                    } else {
                        b"\0" as *const u8 as *const libc::c_char
                    },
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
                            b"%s has been replaced with an untailable file%s\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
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
                            b"%s has been replaced with an untailable file%s\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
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
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
    } else {
        (*f).remote = fremote(fd, pretty_name(f));
        if (*f).remote as libc::c_int != 0 && !disable_inotify {
            ok = 0 as libc::c_int != 0;
            (*f).errnum = -(1 as libc::c_int);
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced with an untailable remote file\0"
                            as *const u8 as *const libc::c_char,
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
                        0 as libc::c_int,
                        gettext(
                            b"%s has been replaced with an untailable remote file\0"
                                as *const u8 as *const libc::c_char,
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
                        0 as libc::c_int,
                        gettext(
                            b"%s has been replaced with an untailable remote file\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
            (*f).ignore = 1 as libc::c_int != 0;
            (*f).remote = 1 as libc::c_int != 0;
        } else {
            (*f).errnum = 0 as libc::c_int;
        }
    }
    new_file = 0 as libc::c_int != 0;
    if !ok {
        close_fd(fd, pretty_name(f));
        close_fd((*f).fd, pretty_name(f));
        (*f).fd = -(1 as libc::c_int);
    } else if prev_errnum != 0 && prev_errnum != 2 as libc::c_int {
        new_file = 1 as libc::c_int != 0;
        if (*f).fd == -(1 as libc::c_int) {} else {
            __assert_fail(
                b"f->fd == -1\0" as *const u8 as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                1064 as libc::c_int as libc::c_uint,
                (*::core::mem::transmute::<
                    &[u8; 40],
                    &[libc::c_char; 40],
                >(b"void recheck(struct File_spec *, _Bool)\0"))
                    .as_ptr(),
            );
        }
        'c_12481: {
            if (*f).fd == -(1 as libc::c_int) {} else {
                __assert_fail(
                    b"f->fd == -1\0" as *const u8 as *const libc::c_char,
                    b"tail.c\0" as *const u8 as *const libc::c_char,
                    1064 as libc::c_int as libc::c_uint,
                    (*::core::mem::transmute::<
                        &[u8; 40],
                        &[libc::c_char; 40],
                    >(b"void recheck(struct File_spec *, _Bool)\0"))
                        .as_ptr(),
                );
            }
        };
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"%s has become accessible\0" as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has become accessible\0" as *const u8 as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has become accessible\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    } else if (*f).fd == -(1 as libc::c_int) {
        new_file = 1 as libc::c_int != 0;
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"%s has appeared;  following new file\0" as *const u8
                        as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has appeared;  following new file\0" as *const u8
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has appeared;  following new file\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    } else if (*f).ino != new_stats.st_ino || (*f).dev != new_stats.st_dev {
        new_file = 1 as libc::c_int != 0;
        if 0 != 0 {
            error(
                0 as libc::c_int,
                0 as libc::c_int,
                gettext(
                    b"%s has been replaced;  following new file\0" as *const u8
                        as *const libc::c_char,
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced;  following new file\0" as *const u8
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
                    0 as libc::c_int,
                    gettext(
                        b"%s has been replaced;  following new file\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        close_fd((*f).fd, pretty_name(f));
    } else {
        close_fd(fd, pretty_name(f));
    }
    if new_file {
        record_open_fd(
            f,
            fd,
            0 as libc::c_int as off_t,
            &mut new_stats,
            if is_stdin as libc::c_int != 0 {
                -(1 as libc::c_int)
            } else {
                blocking as libc::c_int
            },
        );
        if new_stats.st_mode & 0o170000 as libc::c_int as libc::c_uint
            == 0o100000 as libc::c_int as libc::c_uint
        {
            xlseek(fd, 0 as libc::c_int as off_t, 0 as libc::c_int, pretty_name(f));
        }
    }
}