pub unsafe extern "C" fn temp_stream(
    mut fp: *mut *mut FILE,
    mut file_name: *mut *mut libc::c_char,
) -> bool {
    static mut tempfile: *mut libc::c_char = 0 as *const libc::c_char
        as *mut libc::c_char;
    static mut tmp_fp: *mut FILE = 0 as *const FILE as *mut FILE;
    if tempfile.is_null() {
        's_103: {
            let mut tempbuf: *mut libc::c_char = 0 as *mut libc::c_char;
            let mut tempbuf_len: size_t = 128 as libc::c_int as size_t;
            loop {
                tempbuf = realloc(tempbuf as *mut libc::c_void, tempbuf_len)
                    as *mut libc::c_char;
                if tempbuf.is_null() {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"failed to make temporary file name\0" as *const u8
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
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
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
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
                    return 0 as libc::c_int != 0;
                }
                if path_search(
                    tempbuf,
                    tempbuf_len,
                    0 as *const libc::c_char,
                    b"cutmp\0" as *const u8 as *const libc::c_char,
                    1 as libc::c_int != 0,
                ) == 0 as libc::c_int
                {
                    break;
                }
                if *__errno_location() != 22 as libc::c_int
                    || ((4096 as libc::c_int / 2 as libc::c_int) as libc::c_ulong)
                        < tempbuf_len
                {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            if *__errno_location() == 22 as libc::c_int {
                                36 as libc::c_int
                            } else {
                                *__errno_location()
                            },
                            gettext(
                                b"failed to make temporary file name\0" as *const u8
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
                                if *__errno_location() == 22 as libc::c_int {
                                    36 as libc::c_int
                                } else {
                                    *__errno_location()
                                },
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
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
                                if *__errno_location() == 22 as libc::c_int {
                                    36 as libc::c_int
                                } else {
                                    *__errno_location()
                                },
                                gettext(
                                    b"failed to make temporary file name\0" as *const u8
                                        as *const libc::c_char,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
                    return 0 as libc::c_int != 0;
                }
                tempbuf_len = (tempbuf_len as libc::c_ulong)
                    .wrapping_mul(2 as libc::c_int as libc::c_ulong) as size_t as size_t;
            }
            tempfile = tempbuf;
            let mut fd: libc::c_int = mkstemp_safer(tempfile);
            if fd < 0 as libc::c_int {
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        *__errno_location(),
                        gettext(
                            b"failed to create temporary file %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                                b"failed to create temporary file %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                                b"failed to create temporary file %s\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempfile),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            } else {
                tmp_fp = fdopen(
                    fd,
                    if 0 as libc::c_int != 0 {
                        b"w+b\0" as *const u8 as *const libc::c_char
                    } else {
                        b"w+\0" as *const u8 as *const libc::c_char
                    },
                );
                if tmp_fp.is_null() {
                    if 0 != 0 {
                        error(
                            0 as libc::c_int,
                            *__errno_location(),
                            gettext(
                                b"failed to open %s for writing\0" as *const u8
                                    as *const libc::c_char,
                            ),
                            quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                                    b"failed to open %s for writing\0" as *const u8
                                        as *const libc::c_char,
                                ),
                                quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                                    b"failed to open %s for writing\0" as *const u8
                                        as *const libc::c_char,
                                ),
                                quotearg_style(shell_escape_always_quoting_style, tempfile),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
                    close(fd);
                    unlink(tempfile);
                } else {
                    record_or_unlink_tempfile(tempfile, tmp_fp);
                    break 's_103;
                }
            }
            free(tempfile as *mut libc::c_void);
            tempfile = 0 as *mut libc::c_char;
            return 0 as libc::c_int != 0;
        }
    } else {
        clearerr_unlocked(tmp_fp);
        if rpl_fseeko(tmp_fp, 0 as libc::c_int as off_t, 0 as libc::c_int)
            < 0 as libc::c_int
            || ftruncate(fileno(tmp_fp), 0 as libc::c_int as __off_t) < 0 as libc::c_int
        {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
                    *__errno_location(),
                    gettext(
                        b"failed to rewind stream for %s\0" as *const u8
                            as *const libc::c_char,
                    ),
                    quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                            b"failed to rewind stream for %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, tempfile),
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
                            b"failed to rewind stream for %s\0" as *const u8
                                as *const libc::c_char,
                        ),
                        quotearg_style(shell_escape_always_quoting_style, tempfile),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
            return 0 as libc::c_int != 0;
        }
    }
    *fp = tmp_fp;
    if !file_name.is_null() {
        *file_name = tempfile;
    }
    return 1 as libc::c_int != 0;
}