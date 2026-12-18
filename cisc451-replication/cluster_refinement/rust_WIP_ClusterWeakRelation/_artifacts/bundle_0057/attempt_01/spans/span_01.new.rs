unsafe extern "C" fn ofile_open(
    files: *mut of_t,
    i_check: idx_t,
    nfiles: idx_t,
) -> bool {
    let mut file_limit = false;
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
            }
            file_limit = true;
            while (*files.offset(i_reopen as isize)).ofd < 0 {
                i_reopen = if i_reopen != 0 {
                    i_reopen - 1
                } else {
                    nfiles - 1
                };
                if i_reopen == i_check {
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
                }
            }
            if rpl_fclose((*files.offset(i_reopen as isize)).ofile) != 0 {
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
            }
            (*files.offset(i_reopen as isize)).ofile = 0 as *mut FILE;
            (*files.offset(i_reopen as isize)).ofd = OFD_APPEND as libc::c_int;
        }
        (*files.offset(i_check as isize)).ofd = fd;
        let ofile: *mut FILE = fdopen(
            fd,
            b"a\0" as *const u8 as *const libc::c_char,
        );
        if ofile.is_null() {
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
 