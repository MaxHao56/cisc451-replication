unsafe extern "C" fn check_file(
    mut infile: *const libc::c_char,
    mut outfile: *const libc::c_char,
    mut delimiter: libc::c_char,
) {
    let mut current_block: u64;
    let mut lb1: linebuffer = linebuffer {
        size: 0,
        length: 0,
        buffer: std::ptr::null_mut(),
    };
    let mut lb2: linebuffer = linebuffer {
        size: 0,
        length: 0,
        buffer: std::ptr::null_mut(),
    };
    let mut thisline: *mut linebuffer = std::ptr::null_mut();
    let mut prevline: *mut linebuffer = std::ptr::null_mut();

    if strcmp(infile, b"-\0" as *const u8 as *const libc::c_char) == 0 as libc::c_int
        || !freopen_safer(infile, b"r\0" as *const u8 as *const libc::c_char, stdin).is_null()
    {
    } else {
        error(
            1,
            *__errno_location(),
            b"%s\0" as *const u8 as *const libc::c_char,
            quotearg_n_style_colon(0, shell_escape_quoting_style, infile),
        );
    }

    if strcmp(outfile, b"-\0" as *const u8 as *const libc::c_char) == 0 as libc::c_int
        || !freopen_safer(outfile, b"w\0" as *const u8 as *const libc::c_char, stdout).is_null()
    {
    } else {
        error(
            1,
            *__errno_location(),
            b"%s\0" as *const u8 as *const libc::c_char,
            quotearg_n_style_colon(0, shell_escape_quoting_style, outfile),
        );
    }

    fadvise(stdin, FADVISE_SEQUENTIAL);
    thisline = &mut lb1;
    prevline = &mut lb2;
    initbuffer(thisline);
    initbuffer(prevline);

    if output_unique != 0 && output_first_repeated != 0 && !count_occurrences {
        let mut prevfield: *mut libc::c_char = std::ptr::null_mut();
        let mut prevlen: idx_t = 0;
        let mut first_group_printed: bool = false;

        while feof_unlocked(stdin) == 0
            && !readlinebuffer_delim(thisline, stdin, delimiter).is_null()
        {
            let mut thislen: idx_t = 0;
            let mut thisfield: *mut libc::c_char = find_field(thisline, &mut thislen);
            let mut new_group: bool = prevfield.is_null()
                || different(thisfield, prevfield, thislen, prevlen) as libc::c_int != 0;

            if new_group
                && grouping as libc::c_uint != GM_NONE as libc::c_int as libc::c_uint
                && (grouping as libc::c_uint == GM_PREPEND as libc::c_int as libc::c_uint
                    || grouping as libc::c_uint == GM_BOTH as libc::c_int as libc::c_uint
                    || first_group_printed
                        && (grouping as libc::c_uint == GM_APPEND as libc::c_int as libc::c_uint
                            || grouping as libc::c_uint
                                == GM_SEPARATE as libc::c_int as libc::c_uint))
            {
                putchar_unlocked(delimiter as libc::c_int);
            }

            if new_group || grouping as libc::c_uint != GM_NONE as libc::c_int as libc::c_uint {
                if fwrite_unlocked(
                    (*thisline).buffer as *const libc::c_void,
                    ::core::mem::size_of::<libc::c_char>() as libc::c_ulong,
                    (*thisline).length as size_t,
                    stdout,
                ) != (*thisline).length as libc::c_ulong
                {
                    write_error();
                }
                swap_lines(&mut prevline, &mut thisline);
                prevfield = thisfield;
                prevlen = thislen;
                first_group_printed = true;
            }
        }

        if (grouping as libc::c_uint == GM_BOTH as libc::c_int as libc::c_uint
            || grouping as libc::c_uint == GM_APPEND as libc::c_int as libc::c_uint)
            && first_group_printed
        {
            putchar_unlocked(delimiter as libc::c_int);
        }
    } else if !readlinebuffer_delim(prevline, stdin, delimiter).is_null() {
        let mut prevlen_0: idx_t = 0;
        let mut prevfield_0: *mut libc::c_char = find_field(prevline, &mut prevlen_0);
        let mut match_count: intmax_t = 0;
        let mut first_delimiter: bool = true;

        loop {
            if feof_unlocked(stdin) != 0 {
                current_block = 6476622998065200121;
                break;
            }

            if readlinebuffer_delim(thisline, stdin, delimiter).is_null() {
                if ferror_unlocked(stdin) != 0 {
                    current_block = 6469497169255231809;
                    break;
                } else {
                    current_block = 6476622998065200121;
                    break;
                }
            } else {
                let mut thislen_0: idx_t = 0;
                let mut thisfield_0: *mut libc::c_char = find_field(thisline, &mut thislen_0);
                let mut match_0: bool =
                    different(thisfield_0, prevfield_0, thislen_0, prevlen_0) as libc::c_int == 0;

                match_count += match_0 as libc::c_long;

                if match_count == i64::MAX {
                    if count_occurrences {
                        error(
                            1,
                            0,
                            gettext(b"too many repeated lines\0" as *const u8 as *const libc::c_char),
                        );
                    }
                    match_count -= 1;
                }

                if delimit_groups as libc::c_uint != DM_NONE as libc::c_int as libc::c_uint {
                    if !match_0 {
                        if match_count != 0 {
                            first_delimiter = false;
                        }
                    } else if match_count == 1 {
                        if delimit_groups as libc::c_uint
                            == DM_PREPEND as libc::c_int as libc::c_uint
                            || delimit_groups as libc::c_uint
                                == DM_SEPARATE as libc::c_int as libc::c_uint
                                && !first_delimiter
                        {
                            putchar_unlocked(delimiter as libc::c_int);
                        }
                    }
                }

                if !match_0 || output_later_repeated != 0 {
                    writeline(prevline, match_0, match_count);
                    swap_lines(&mut prevline, &mut thisline);
                    prevfield_0 = thisfield_0;
                    prevlen_0 = thislen_0;
                    if !match_0 {
                        match_count = 0;
                    }
                }
            }
        }

        match current_block {
            6469497169255231809 => {}
            _ => {
                writeline(prevline, false, match_count);
            }
        }
    }

    if ferror_unlocked(stdin) != 0 || rpl_fclose(stdin) != 0 {
        error(
            1,
            *__errno_location(),
            gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
            quotearg_style(shell_escape_always_quoting_style, infile),
        );
    }

    free(lb1.buffer as *mut libc::c_void);
    free(lb2.buffer as *mut libc::c_void);
}
unsafe fn main_0(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
) -> libc::c_int {
    let mut optc: libc::c_int = 0 as libc::c_int;
    let mut posixly_correct: bool = !(getenv(
        b"POSIXLY_CORRECT\0" as *const u8 as *const libc::c_char,
    ))
        .is_null();
    let mut skip_field_option_type: Skip_field_option_type = SFO_NONE;
    let mut nfiles: libc::c_int = 0 as libc::c_int;
    let mut file: [*const libc::c_char; 2] = [0 as *const libc::c_char; 2];
    let mut delimiter: libc::c_char = '\n' as i32 as libc::c_char;
    let mut output_option_used: bool = 0 as libc::c_int != 0;
    file[1 as libc::c_int as usize] = b"-\0" as *const u8 as *const libc::c_char;
    file[0 as libc::c_int as usize] = file[1 as libc::c_int as usize];
    set_program_name(*argv.offset(0 as libc::c_int as isize));
    setlocale(6 as libc::c_int, b"\0" as *const u8 as *const libc::c_char);
    bindtextdomain(
        b"coreutils\0" as *const u8 as *const libc::c_char,
        b"/usr/local/share/locale\0" as *const u8 as *const libc::c_char,
    );
    textdomain(b"coreutils\0" as *const u8 as *const libc::c_char);
    atexit(Some(close_stdout as unsafe extern "C" fn() -> ()));
    loop {
        if optc == -(1 as libc::c_int)
            || posixly_correct as libc::c_int != 0 && nfiles != 0 as libc::c_int
            || {
                optc = getopt_long(
                    argc,
                    argv,
                    b"-0123456789Dcdf:is:uw:z\0" as *const u8 as *const libc::c_char,
                    longopts.as_ptr(),
                    0 as *mut libc::c_int,
                );
                optc == -(1 as libc::c_int)
            }
        {
            if argc <= optind {
                break;
            }
            if nfiles == 2 as libc::c_int {
                if 0 != 0 {
                    error(
                        0 as libc::c_int,
                        0 as libc::c_int,
                        gettext(
                            b"extra operand %s\0" as *const u8 as *const libc::c_char,
                        ),
                        quote(*argv.offset(optind as isize)),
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
                                b"extra operand %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quote(*argv.offset(optind as isize)),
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
                                b"extra operand %s\0" as *const u8 as *const libc::c_char,
                            ),
                            quote(*argv.offset(optind as isize)),
                        );
                        if __errstatus != 0 as libc::c_int {
                            unreachable!();
                        } else {};
                        
                    });
                };
                usage(1 as libc::c_int);
            }
            let fresh0 = optind;
            optind = optind + 1;
            let fresh1 = nfiles;
            nfiles = nfiles + 1;
            file[fresh1 as usize] = *argv.offset(fresh0 as isize);
        } else {
            match optc {
                1 => {
                    let mut size: intmax_t = 0;
                    if *optarg.offset(0 as libc::c_int as isize) as libc::c_int
                        == '+' as i32 && !strict_posix2()
                        && xstrtoimax(
                            optarg,
                            0 as *mut *mut libc::c_char,
                            10 as libc::c_int,
                            &mut size,
                            b"\0" as *const u8 as *const libc::c_char,
                        ) as libc::c_uint
                            <= LONGINT_OVERFLOW as libc::c_int as libc::c_uint
                    {
                        skip_chars = if size < 9223372036854775807 as libc::c_long {
                            size
                        } else {
                            9223372036854775807 as libc::c_long
                        };
                    } else if nfiles == 2 as libc::c_int {
                        if 0 != 0 {
                            error(
                                0 as libc::c_int,
                                0 as libc::c_int,
                                gettext(
                                    b"extra operand %s\0" as *const u8 as *const libc::c_char,
                                ),
                                quote(optarg),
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
                                        b"extra operand %s\0" as *const u8 as *const libc::c_char,
                                    ),
                                    quote(optarg),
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
                                        b"extra operand %s\0" as *const u8 as *const libc::c_char,
                                    ),
                                    quote(optarg),
                                );
                                if __errstatus != 0 as libc::c_int {
                                    unreachable!();
                                } else {};
                                
 