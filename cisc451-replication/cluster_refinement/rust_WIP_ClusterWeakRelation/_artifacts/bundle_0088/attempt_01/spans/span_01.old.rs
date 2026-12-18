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
            next_file_name();
            let ref mut fresh20 = (*files.offset(i_file as isize)).of_name;
            *fresh20 = xstrdup(outfile);
            (*files.offset(i_file as isize)).ofd = OFD_NEW as libc::c_int;
            let ref mut fresh21 = (*files.offset(i_file as isize)).ofile;
            *fresh21 = 0 as *mut FILE;
            (*files.offset(i_file as isize)).opid = 0 as libc::c_int;
            i_file += 1;
            i_file;
        }
        i_file = 0 as libc::c_int as idx_t;
        file_limit = 0 as libc::c_int != 0;
    }
    's_76: loop {
        let mut bp: *mut libc::c_char = buf;
        let mut eob: *mut libc::c_char = 0 as *mut libc::c_char;
        let mut n_read: ssize_t = read(
            0 as libc::c_int,
            buf as *mut libc::c_void,
            bufsize as size_t,
        );
        if n_read < 0 as libc::c_int as libc::c_long {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    *__errno_location(),
                    b"%s\0" as *const u8 as *const libc::c_char,
                    quotearg_n_style_colon(
                        0 as libc::c_int,
                        shell_escape_quoting_style,
                        infile,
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
                            infile,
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
                            infile,
                        ),
                    );
                    if __errstatus != 0 as libc::c_int {
                        unreachable!();
                    } else {};
                    
                });
            };
        } else if n_read == 0 as libc::c_int as libc::c_long {
            break;
        }
        eob = buf.offset(n_read as isize);
        while bp != eob {
            let mut to_write: idx_t = 0;
            let mut next: bool = 0 as libc::c_int != 0;
            let mut bp_out: *mut libc::c_char = memchr(
                bp as *const libc::c_void,
                eolchar,
                eob.offset_from(bp) as libc::c_long as libc::c_ulong,
            ) as *mut libc::c_char;
            if !bp_out.is_null() {
                bp_out = bp_out.offset(1);
                bp_out;
                next = 1 as libc::c_int != 0;
            } else {
                bp_out = eob;
            }
            to_write = bp_out.offset_from(bp) as libc::c_long;
            if k != 0 {
                if line_no == k && unbuffered as libc::c_int != 0 {
                    if full_write(
                        1 as libc::c_int,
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
                        1 as libc::c_int as size_t,
                        stdout,
                    ) != 1 as libc::c_int as libc::c_ulong
                {
                    write_error();
                }
                if next {
                    line_no = if line_no == n {
                        1 as libc::c_int as libc::c_long
                    } else {
                        line_no + 1 as libc::c_int as libc::c_long
                    };
                }
            } else {
                file_limit = (file_limit as libc::c_int
                    | ofile_open(files, i_file, n) as libc::c_int) != 0;
                if unbuffered {
                    if full_write(
                        (*files.offset(i_file as isize)).ofd,
                        bp as *const libc::c_void,
                        to_write as size_t,
                    ) != to_write as libc::c_ulong && !ignorable(*__errno_location())
                    {
                        if 0 != 0 {
                            error(
                                1 as libc::c_int,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0 as libc::c_int,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_file as isize)).of_name,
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
                                        (*files.offset(i_file as isize)).of_name,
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
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 as libc::c_int {
                                    unreachable!();
                                } else {};
                                
                            });
                        };
                    }
                } else if fwrite_unlocked(
                    bp as *const libc::c_void,
                    to_write as size_t,
                    1 as libc::c_int as size_t,
                    (*files.offset(i_file as isize)).ofile,
                ) != 1 as libc::c_int as libc::c_ulong && !ignorable(*__errno_location())
                {
                    if 0 != 0 {
                        error(
                            1 as libc::c_int,
                            *__errno_location(),
                            b"%s\0" as *const u8 as *const libc::c_char,
                            quotearg_n_style_colon(
                                0 as libc::c_int,
                                shell_escape_quoting_style,
                                (*files.offset(i_file as isize)).of_name,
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
                                    (*files.offset(i_file as isize)).of_name,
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
                                    (*files.offset(i_file as isize)).of_name,
                                ),
                            );
                            if __errstatus != 0 as libc::c_int {
                                unreachable!();
                            } else {};
                            
                        });
                    };
                }
                if !ignorable(*__errno_location()) {
                    wrote = 1 as libc::c_int != 0;
                }
                if file_limit {
                    if rpl_fclose((*files.offset(i_file as isize)).ofile)
                        != 0 as libc::c_int
                    {
                        if 0 != 0 {
                            error(
                                1 as libc::c_int,
                                *__errno_location(),
                                b"%s\0" as *const u8 as *const libc::c_char,
                                quotearg_n_style_colon(
                                    0 as libc::c_int,
                                    shell_escape_quoting_style,
                                    (*files.offset(i_file as isize)).of_name,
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
                                        (*files.offset(i_file as isize)).of_name,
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
                                        (*files.offset(i_file as isize)).of_name,
                                    ),
                                );
                                if __errstatus != 0 as libc::c_int {
                                    unreachable!();
                                } else {};
                                
                            });
                        };
                    }
                    let ref mut fresh22 = (*files.offset(i_file as isize)).ofile;
                    *fresh22 = 0 as *mut FILE;
                    (*files.offset(i_file as isize)).ofd = OFD_APPEND as libc::c_int;
                }
                if next as libc::c_int != 0
                    && {
                        i_file += 1;
                        i_file == n
                    }
                {
                    wrapped = 1 as libc::c_int != 0;
                    if !wrote {
                        break 's_76;
                    }
                    wrote = 0 as libc::c_int != 0;
                    i_file = 0 as libc::c_int as idx_t;
                }
            }
            bp = bp_out;
        }
    }
    if k == 0 {
        let mut ceiling: idx_t = if wrapped as libc::c_int != 0 { n } else { i_file };
        i_file = 0 as libc::c_int as idx_t;
        while i_file < n {
            if i_file >= ceiling && !elide_empty_files {
                file_limit = (file_limit as libc::c_int
                    | ofile_open(files, i_file, n) as libc::c_int) != 0;
            }
            if (*files.offset(i_file as isize)).ofd >= 0 as libc::c_int {
                closeout(
                    (*files.offset(i_file as isize)).ofile,
                    (*files.offset(i_file as isize)).ofd,
                    (*files.offset(i_file as isize)).opid,
                    (*files.offset(i_file as isize)).of_name,
                );
            }
            (*files.offset(i_file as isize)).ofd = OFD_APPEND as libc::c_int;
            i_file += 1;
            i_file;
        }
    }
}