unsafe extern "C" fn ofile_open(
    mut files: *mut of_t,
    mut i_check: idx_t,
    mut nfiles: idx_t,
) -> bool {
    let mut file_limit: bool = false;
    if (*files.offset(i_check as isize)).ofd <= OFD_NEW as libc::c_int {
        let mut fd: libc::c_int = 0;
        let mut i_reopen: idx_t = if i_check != 0 {
            i_check - 1
        } else {
            nfiles - 1
        };
        loop {
            if (*files.offset(i_check as isize)).ofd == OFD_NEW as libc::c_int {
                fd = create((*files.offset(i_check as isize)).of_name);
            } else {
                fd = open_safer(
                    (*files.offset(i_check as isize)).of_name,
                    0o1 | 0 | 0o2000 | 0o4000,
                );
            }
            if 0 <= fd {
                break;
            }
            if !(*__errno_location() == 24 || *__errno_location() == 23) {
                if false {
                    error(
                        1,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
            file_limit = true;
            while (*files.offset(i_reopen as isize)).ofd < 0 {
                i_reopen = if i_reopen != 0 {
                    i_reopen - 1
                } else {
                    nfiles - 1
                };
                if i_reopen == i_check {
                    if false {
                        error(
                            1,
                            *__errno_location(),
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
                            ),
                        );
                        if 1 != 0 {
                            unreachable!();
                        }
                    } else {
                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            *__errno_location(),
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }

                        let __errstatus: libc::c_int = 1;
                        error(
                            __errstatus,
                            *__errno_location(),
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
                            ),
                        );
                        if __errstatus != 0 {
                            unreachable!();
                        }
                    };
                }
            }
            if rpl_fclose((*files.offset(i_reopen as isize)).ofile) != 0 {
                if false {
                    error(
                        1,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_reopen as isize)).of_name,
                        ),
                    );
                    if 1 != 0 {
                        unreachable!();
                    }
                } else {
                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_reopen as isize)).of_name,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }

                    let __errstatus: libc::c_int = 1;
                    error(
                        __errstatus,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0,
                            shell_escape_quoting_style,
                            (*files.offset(i_reopen as isize)).of_name,
                        ),
                    );
                    if __errstatus != 0 {
                        unreachable!();
                    }
                };
            }
            (*files.offset(i_reopen as isize)).ofile = 0 as *mut FILE;
            (*files.offset(i_reopen as isize)).ofd = OFD_APPEND as libc::c_int;
        }
        (*files.offset(i_check as isize)).ofd = fd;
        let mut ofile: *mut FILE = fdopen(
            fd,
            b"a\0" as *const u8 as *const libc::c_char,
        );
        if ofile.is_null() {
            if false {
                error(
                    1,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        (*files.offset(i_check as isize)).of_name,
                    ),
                );
                if 1 != 0 {
                    unreachable!();
                }
            } else {
                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        (*files.offset(i_check as isize)).of_name,
                    ),
                );
                if __errstatus != 0 {
                    unreachable!();
                }

                let __errstatus: libc::c_int = 1;
                error(
                    __errstatus,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0,
                        shell_escape_quoting_style,
                        (*files.offset(i_check as isize)).of_name,
                    ),
                );
                if __errstatus != 0 {
                    unreachable!();
                }
            };
        }
        (*files.offset(i_check as isize)).ofile = ofile;
        (*files.offset(i_check as isize)).opid = filter_pid;
        filter_pid = 0;
    }
    return file_limit;
}
unsafe extern "C" fn lines_rr(
    mut k: intmax_t,
    mut n: intmax_t,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
    mut filesp: *mut *mut of_t,
) {
    let mut wrapped: bool = 0 as libc::c_int != 0;
    let mut wrote: bool = 0 as libc::c_int != 0;
    let mut file_limit: bool = false;
    let mut i_file: idx_t = 0;
    let mut files: *mut of_t = 0 as *mut of_t;
    let mut line_no: intmax_t = 0;
    if k != 0 {
        line_no = 1 as libc::c_int as intmax_t;
    } else {
        if (9223372036854775807 as libc::c_long) < n {
            xalloc_die();
        }
        *filesp = xinmalloc(n, ::core::mem::size_of::<of_t>() as libc::c_ulong as idx_t)
            as *mut of_t;
        files = *filesp;
        i_file = 0 as libc::c_int as idx_t;
        while i_file < n {
 