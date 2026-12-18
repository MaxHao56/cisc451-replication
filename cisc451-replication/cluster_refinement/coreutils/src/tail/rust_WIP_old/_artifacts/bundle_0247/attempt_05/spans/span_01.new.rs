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
    let mut ok: bool = true;
    let mut is_stdin: bool = strcmp(
        (*f).name,
        b"-\0" as *const u8 as *const libc::c_char,
    ) == 0;
    let mut was_tailable: bool = (*f).tailable;
    let mut prev_errnum: libc::c_int = (*f).errnum;
    let mut new_file: bool = false;
    let mut fd: libc::c_int = if is_stdin {
        0
    } else {
        open_safer(
            (*f).name,
            0
                | (if blocking {
                    0
                } else {
                    0o4000
                }),
        )
    };
    if valid_file_spec(f) {} else {
        __assert_fail(
            b"valid_file_spec (f)\0" as *const u8 as *const libc::c_char,
            b"tail.c\0" as *const u8 as *const libc::c_char,
            987,
            (*::core::mem::transmute::<
                &[u8; 40],
                &[libc::c_char; 40],
            >(b"void recheck(struct File_spec *, _Bool)\0"))
                .as_ptr(),
        );
    }
    {
        if valid_file_spec(f) {} else {
            __assert_fail(
                b"valid_file_spec (f)\0" as *const u8 as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                987,
                (*::core::mem::transmute::<
                    &[u8; 40],
                    &[libc::c_char; 40],
                >(b"void recheck(struct File_spec *, _Bool)\0"))
                    .as_ptr(),
            );
        }
    };
    (*f)
        .tailable = reopen_inaccessible_files == 0
        || fd != -(1 as libc::c_int);
    if !disable_inotify && lstat((*f).name, &mut new_stats) == 0
        && new_stats.st_mode & 0o170000 == 0o120000
    {
        ok = false;
        (*f).errnum = -(1 as libc::c_int);
        (*f).ignore = reopen_inaccessible_files != 0;
        if false {
            error(
                0,
                0,
                gettext(
                    b"%s has been replaced with an untailable symbolic link\0"
                        as *const u8 as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has been replaced with an untailable symbolic link\0"
                            as *const u8 as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has been replaced with an untailable symbolic link\0"
                            as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
        };
    } else if fd == -(1 as libc::c_int) || fstat(fd, &mut new_stats) < 0 {
        ok = false;
        (*f).errnum = *__errno_location();
        if !(*f).tailable {
            if was_tailable {
                if false {
                    error(
                        0,
                        (*f).errnum,
                        gettext(
                            b"%s has become inaccessible\0" as *const u8
                                as *const libc::c_char,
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
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                    ({
                        let __errstatus: libc::c_int = 0;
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
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    });
                };
            }
        } else if prev_errnum != *__errno_location() {
            if false {
                error(
                    0,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        pretty_name(f),
                    ),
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            pretty_name(f),
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
            };
        }
    } else if !(new_stats.st_mode & 0o170000 == 0o100000
        || new_stats.st_mode & 0o170000 == 0o10000
        || new_stats.st_mode & 0o170000 == 0o140000
        || new_stats.st_mode & 0o170000 == 0o20000)
    {
        ok = false;
        (*f).errnum = -(1 as libc::c_int);
        (*f).tailable = false;
        (*f)
            .ignore = reopen_inaccessible_files != 0
            && follow_mode as libc::c_uint
                != Follow_name as libc::c_int as libc::c_uint;
        if was_tailable as libc::c_int != 0 || prev_errnum != (*f).errnum {
            if false {
                error(
                    0,
                    0,
                    gettext(
                        b"%s has been replaced with an untailable file%s\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    if (*f).ignore {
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
                            b"%s has been replaced with an untailable file%s\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            pretty_name(f),
                        ),
                        if (*f).ignore {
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
                            b"%s has been replaced with an untailable file%s\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(
                            shell_escape_always_quoting_style,
                            pretty_name(f),
                        ),
                        if (*f).ignore {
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
    } else {
        (*f).remote = fremote(fd, pretty_name(f));
        if (*f).remote != 0 {
            ok = false;
            (*f).errnum = -(1 as libc::c_int);
            if false {
                error(
                    0,
                    0,
                    gettext(
                        b"%s has been replaced with an untailable remote file\0"
                            as *const u8 as *const libc::c_char,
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
                        0,
                        gettext(
                            b"%s has been replaced with an untailable remote file\0"
                                as *const u8 as *const libc::c_char,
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
                        0,
                        gettext(
                            b"%s has been replaced with an untailable remote file\0"
                                as *const u8 as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
            };
            (*f).ignore = true;
            (*f).remote = true;
        } else {
            (*f).errnum = 0;
        }
    }
    new_file = false;
    if !ok {
        close_fd(fd, pretty_name(f));
        close_fd((*f).fd, pretty_name(f));
        (*f).fd = -(1 as libc::c_int);
    } else if prev_errnum != 0 && prev_errnum != 2 {
        new_file = true;
        if (*f).fd == -(1 as libc::c_int) {} else {
            __assert_fail(
                b"f->fd == -1\0" as *const u8 as *const libc::c_char,
                b"tail.c\0" as *const u8 as *const libc::c_char,
                1064,
                (*::core::mem::transmute::<
                    &[u8; 40],
                    &[libc::c_char; 40],
                >(b"void recheck(struct File_spec *, _Bool)\0"))
                    .as_ptr(),
            );
        }
        {
            if (*f).fd == -(1 as libc::c_int) {} else {
                __assert_fail(
                    b"f->fd == -1\0" as *const u8 as *const libc::c_char,
                    b"tail.c\0" as *const u8 as *const libc::c_char,
                    1064,
                    (*::core::mem::transmute::<
                        &[u8; 40],
                        &[libc::c_char; 40],
                    >(b"void recheck(struct File_spec *, _Bool)\0"))
                        .as_ptr(),
                );
            }
        };
        if false {
            error(
                0,
                0,
                gettext(
                    b"%s has become accessible\0" as *const u8 as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has become accessible\0" as *const u8 as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has become accessible\0" as *const u8 as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
        };
    } else if (*f).fd == -(1 as libc::c_int) {
        new_file = true;
        if false {
            error(
                0,
                0,
                gettext(
                    b"%s has appeared;  following new file\0" as *const u8
                        as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has appeared;  following new file\0" as *const u8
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
                    0,
                    gettext(
                        b"%s has appeared;  following new file\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            });
        };
    } else if (*f).ino != new_stats.st_ino || (*f).dev != new_stats.st_dev {
        new_file = true;
        if false {
            error(
                0,
                0,
                gettext(
                    b"%s has been replaced;  following new file\0" as *const u8
                        as *const libc::c_char,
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
                    0,
                    gettext(
                        b"%s has been replaced;  following new file\0" as *const u8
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
                    0,
                    gettext(
                        b"%s has been replaced;  following new file\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, pretty_name(f)),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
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
            0 as off_t,
            &mut new_stats,
            if is_stdin {
                -(1 as libc::c_int)
            } else {
                blocking as libc::c_int
            },
        );
        if new_stats.st_mode & 0o170000 == 0o100000
        {
            xlseek(fd, 0 as off_t, 0, pretty_name(f));
        }
    }
}
unsafe extern "C" fn any_live_files(
    mut f: *const File_spec,
    mut n_files: size_t,
) -> bool {
    if reopen_inaccessible_files as libc::c_int != 0
        && follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint
    {
        return 1 as libc::c_int != 0;
    }
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
        if 0 as libc::c_int <= (*f.offset(i as isize)).fd {
            return 1 as libc::c_int != 0
        } else if !(*f.offset(i as isize)).ignore
            && reopen_inaccessible_files as libc::c_int != 0
        {
            return 1 as libc::c_int != 0
        }
        i = i.wrapping_add(1);
        i;
    }
 