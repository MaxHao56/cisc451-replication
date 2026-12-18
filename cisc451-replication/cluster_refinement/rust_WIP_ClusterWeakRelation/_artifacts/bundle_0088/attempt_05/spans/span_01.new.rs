    let mut file_limit: bool = false;
    let mut i_file: idx_t = 0;
    let mut files: *mut of_t = std::ptr::null_mut();
    let mut line_no: intmax_t = 0;
    if k != 0 {
        line_no = 1;
    } else {
        if (9223372036854775807 as libc::c_long) < n {
            xalloc_die();
        }
        *filesp = xinmalloc(n, ::core::mem::size_of::<of_t>() as libc::c_ulong as idx_t)
            as *mut of_t;
        files = *filesp;
        i_file = 0;
        while i_file < n {
            next_file_name();
            (*files.offset(i_file as isize)).of_name = xstrdup(outfile);
            (*files.offset(i_file as isize)).ofd = OFD_NEW as libc::c_int;
            (*files.offset(i_file as isize)).ofile = std::ptr::null_mut();
            (*files.offset(i_file as isize)).opid = 0;
            i_file += 1;
        }
        i_file = 0;
        file_limit = false;
    }
    's_76: loop {
        let mut bp: *mut libc::c_char = buf;
        let mut eob: *mut libc::c_char = std::ptr::null_mut();
        let mut n_read: ssize_t = read(
            0,
            buf as *mut libc::c_void,
            bufsize as size_t,
        );
        if n_read < 0 {
            if 0 != 0 {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        infile,
                    ),
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                ({
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
                ({
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            infile,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                });
            };
        } else if n_read == 0 {
            break;
        }
        eob = buf.offset(n_read as isize);
        while bp != eob {
            let mut to_write: idx_t = 0;
            let mut next: bool = false;
            let mut bp_out: *mut libc::c_char = memchr(
                bp as *const libc::c_void,
                eolchar,
                eob.offset_from(bp) as libc::c_long as libc::c_ulong,
            ) as *mut libc::c_char;
            if !bp_out.is_null() {
                bp_out = bp_out.offset(1);
                next = true;
            } else {
                bp_out = eob;
            }
            to_write = bp_out.offset_from(bp) as libc::c_long as idx_t;
            if k != 0 {
                if line_no == k && unbuffered != 0 {
                    if full_write(
                        1,
                        bp as *const libc::c_void,
                        to_write as size_t,
                    ) != to_write as libc::c_ulong
                    {
                        write_error();
                    }
                } else if line_no == k
                    && fwrite_unlocked(
                        bp as *const libc::c_void,
                        to_write as size_t,
                        1,
                        stdout,
                    ) != 1
                {
                    write_error();
                }
                if next {
                    line_no = if line_no == n {
                        1
                    } else {
                        line_no + 1
                    };
                }
            } else {
                file_limit = (file_limit as libc::c_int | ofile_open(files, i_file, n) as libc::c_int) != 0;
                if unbuffered != 0 {
                    if full_write(
                        (*files.offset(i_file as isize)).ofd,
                        bp as *const libc::c_void,
                        to_write as size_t,
                    ) != to_write as libc::c_ulong && !ignorable(*__errno_location())
                    {
                        if 0 != 0 {
                            error(
                                1,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_file as isize)).of_name,
                                ),
                            );
                            if 1 != 0 {
                                unreachable!();
                            }
                        } else {
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                        };
                    }
                } else {
                    if fwrite_unlocked(
                        bp as *const libc::c_void,
                        to_write as size_t,
                        1,
                        (*files.offset(i_file as isize)).ofile,
                    ) != 1 && !ignorable(*__errno_location())
                    {
                        if 0 != 0 {
                            error(
                                1,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_file as isize)).of_name,
                                ),
                            );
                            if 1 != 0 {
                                unreachable!();
                            }
                        } else {
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                        };
                    }
                }
                if !ignorable(*__errno_location()) {
                    wrote = true;
                }
                if file_limit {
                    if rpl_fclose((*files.offset(i_file as isize)).ofile)
                        != 0
                    {
                        if 0 != 0 {
                            error(
                                1,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_file as isize)).of_name,
                                ),
                            );
                            if 1 != 0 {
                                unreachable!();
                            }
                        } else {
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                            ({
                                let __errstatus: libc::c_int = 1;
                                error(
                                    __errstatus,
                                    *__errno_location(),
                                    b"%s\0" as *const u8 as *const libc::c_char,
                                    quotearg_n_style_colon(
                                        0,
                                        shell_escape_quoting_style,
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 {
                                    unreachable!();
                                }
                            });
                        };
                    }
                    (*files.offset(i_file as isize)).ofile = std::ptr::null_mut();
                    (*files.offset(i_file as isize)).ofd = OFD_APPEND as libc::c_int;
                }
                if next
                    && {
                        i_file += 1;
                        i_file == n
                    }
                {
                    wrapped = true;
                    if !wrote {
                        break 's_76;
                    }
                    wrote = false;
                    i_file = 0;
                }
            }
            bp = bp_out;
        }
    }
    if k == 0 {
        let ceiling: idx_t = if wrapped { n } else { i_file };
        i_file = 0;
        while i_file < n {
            if i_file >= ceiling && !elide_empty_files {
                file_limit = (file_limit as libc::c_int | ofile_open(files, i_file, n) as libc::c_int) != 0;
            }
            if (*files.offset(i_file as isize)).ofd >= 0 {
                closeout(
                    (*files.offset(i_file as isize)).ofile,
                    (*files.offset(i_file as isize)).ofd,
                    (*files.offset(i_file as isize)).opid,
                    (*files.offset(i_file as isize)).of_name,
                );
            }
            (*files.offset(i_file as isize)).ofd = OFD_APPEND as libc::c_int;
            i_file += 1;
        }
    }
}
unsafe extern "C" fn strtoint_die(
    mut msgid: *const libc::c_char,
    mut arg: *const libc::c_char,
) {
    if 0 != 0 {
        error(
            1 as libc::c_int,
            if *__errno_location() == 22 as libc::c_int {
                0 as libc::c_int
            } else {
                *__errno_location()
            },
            b"%s: %s\0" as *const u8 as *const libc::c_char,
            gettext(msgid),
            quote(arg),
        );
        if 1 as libc::c_int != 0 as libc::c_int {
            unreachable!();
        } else {};
    } else {
        ({
            let __errstatus: libc::c_int = 1 as libc::c_int;
 