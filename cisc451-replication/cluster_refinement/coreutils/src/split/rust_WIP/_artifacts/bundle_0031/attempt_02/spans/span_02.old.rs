unsafe extern "C" fn ofile_open(
    mut files: *mut of_t,
    mut i_check: idx_t,
    mut nfiles: idx_t,
) -> bool {
    let mut file_limit: bool = 0 as libc::c_int != 0;
    if (*files.offset(i_check as isize)).ofd <= OFD_NEW as libc::c_int {
        let mut fd: libc::c_int = 0;
        let mut i_reopen: idx_t = if i_check != 0 {
            i_check - 1 as libc::c_int as libc::c_long
        } else {
            nfiles - 1 as libc::c_int as libc::c_long
        };
        loop {
            if (*files.offset(i_check as isize)).ofd == OFD_NEW as libc::c_int {
                fd = create((*files.offset(i_check as isize)).of_name);
            } else {
                fd = open_safer(
                    (*files.offset(i_check as isize)).of_name,
                    0o1 as libc::c_int | 0 as libc::c_int | 0o2000 as libc::c_int
                        | 0o4000 as libc::c_int,
                );
            }
            if 0 as libc::c_int <= fd {
                break;
            }
            if !(*__errno_location() == 24 as libc::c_int
                || *__errno_location() == 23 as libc::c_int)
            {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
            file_limit = 1 as libc::c_int != 0;
            while (*files.offset(i_reopen as isize)).ofd < 0 as libc::c_int {
                i_reopen = if i_reopen != 0 {
                    i_reopen - 1 as libc::c_int as libc::c_long
                } else {
                    nfiles - 1 as libc::c_int as libc::c_long
                };
                if i_reopen == i_check {
                    if 0 != 0 {
                        error(
                            1 as libc::c_int,
                            *__errno_location(),
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_check as isize)).of_name,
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
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0 as libc::c_int,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_check as isize)).of_name,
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
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0 as libc::c_int,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_check as isize)).of_name,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
                }
            }
            if rpl_fclose((*files.offset(i_reopen as isize)).ofile) != 0 as libc::c_int {
                if 0 != 0 {
                    error(
                        1 as libc::c_int,
                        *__errno_location(),
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            (*files.offset(i_reopen as isize)).of_name,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_reopen as isize)).of_name,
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
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_reopen as isize)).of_name,
                            ),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
            }
            let ref mut fresh18 = (*files.offset(i_reopen as isize)).ofile;
            *fresh18 = 0 as *mut FILE;
            (*files.offset(i_reopen as isize)).ofd = OFD_APPEND as libc::c_int;
        }
        (*files.offset(i_check as isize)).ofd = fd;
        let mut ofile: *mut FILE = fdopen(
            fd,
            b"a\0" as *const u8 as *const libc::c_char,
        );
        if ofile.is_null() {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        (*files.offset(i_check as isize)).of_name,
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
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
                        b"%s\0" as *const u8 as *const libc::c_char,
                        quotearg_n_style_colon(
                            0 as libc::c_int,
                            shell_escape_quoting_style,
                            (*files.offset(i_check as isize)).of_name,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        }
        let ref mut fresh19 = (*files.offset(i_check as isize)).ofile;
        *fresh19 = ofile;
        (*files.offset(i_check as isize)).opid = filter_pid;
        filter_pid = 0 as libc::c_int;
    }
    return file_limit;
}