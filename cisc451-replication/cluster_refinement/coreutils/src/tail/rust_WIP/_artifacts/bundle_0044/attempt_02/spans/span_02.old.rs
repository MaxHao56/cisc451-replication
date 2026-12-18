unsafe extern "C" fn parse_obsolete_option(
    mut argc: libc::c_int,
    mut argv: *const *mut libc::c_char,
    mut n_units: *mut uintmax_t,
) -> bool {
    let mut p: *const libc::c_char = 0 as *const libc::c_char;
    let mut n_string: *const libc::c_char = 0 as *const libc::c_char;
    let mut n_string_end: *const libc::c_char = 0 as *const libc::c_char;
    let mut default_count: libc::c_int = 10 as libc::c_int;
    let mut t_from_start: bool = false;
    let mut t_count_lines: bool = 1 as libc::c_int != 0;
    let mut t_forever: bool = 0 as libc::c_int != 0;
    if !(argc == 2 as libc::c_int
        || argc == 3 as libc::c_int
            && !(*(*argv.offset(2 as libc::c_int as isize))
                .offset(0 as libc::c_int as isize) as libc::c_int == '-' as i32
                && *(*argv.offset(2 as libc::c_int as isize))
                    .offset(1 as libc::c_int as isize) as libc::c_int != 0)
        || 3 as libc::c_int <= argc && argc <= 4 as libc::c_int
            && strcmp(
                *argv.offset(2 as libc::c_int as isize),
                b"--\0" as *const u8 as *const libc::c_char,
            ) == 0 as libc::c_int)
    {
        return 0 as libc::c_int != 0;
    }
    let mut posix_ver: libc::c_int = posix2_version();
    let mut obsolete_usage: bool = posix_ver < 200112 as libc::c_int;
    let mut traditional_usage: bool = obsolete_usage as libc::c_int != 0
        || 200809 as libc::c_int <= posix_ver;
    p = *argv.offset(1 as libc::c_int as isize);
    let fresh5 = p;
    p = p.offset(1);
    match *fresh5 as libc::c_int {
        43 => {
            if !traditional_usage {
                return 0 as libc::c_int != 0;
            }
            t_from_start = 1 as libc::c_int != 0;
        }
        45 => {
            if !obsolete_usage
                && *p
                    .offset(
                        (*p.offset(0 as libc::c_int as isize) as libc::c_int
                            == 'c' as i32) as libc::c_int as isize,
                    ) == 0
            {
                return 0 as libc::c_int != 0;
            }
            t_from_start = 0 as libc::c_int != 0;
        }
        _ => return 0 as libc::c_int != 0,
    }
    n_string = p;
    while (*p as libc::c_uint).wrapping_sub('0' as i32 as libc::c_uint)
        <= 9 as libc::c_int as libc::c_uint
    {
        p = p.offset(1);
        p;
    }
    n_string_end = p;
    let mut current_block_19: u64;
    match *p as libc::c_int {
        98 => {
            default_count *= 512 as libc::c_int;
            current_block_19 = 12856559154846489347;
        }
        99 => {
            current_block_19 = 12856559154846489347;
        }
        108 => {
            current_block_19 = 7044594549367080378;
        }
        _ => {
            current_block_19 = 5783071609795492627;
        }
    }
    match current_block_19 {
        12856559154846489347 => {
            t_count_lines = 0 as libc::c_int != 0;
            current_block_19 = 7044594549367080378;
        }
        _ => {}
    }
    match current_block_19 {
        7044594549367080378 => {
            p = p.offset(1);
            p;
        }
        _ => {}
    }
    if *p as libc::c_int == 'f' as i32 {
        t_forever = 1 as libc::c_int != 0;
        p = p.offset(1);
        p;
    }
    if *p != 0 {
        return 0 as libc::c_int != 0;
    }
    if n_string == n_string_end {
        *n_units = default_count as uintmax_t;
    } else if xstrtoumax(
        n_string,
        0 as *mut *mut libc::c_char,
        10 as libc::c_int,
        n_units,
        b"b\0" as *const u8 as *const libc::c_char,
    ) as libc::c_uint & !(LONGINT_INVALID_SUFFIX_CHAR as libc::c_int) as libc::c_uint
        != LONGINT_OK as libc::c_int as libc::c_uint
    {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                *__errno_location(),
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                gettext(b"invalid number\0" as *const u8 as *const libc::c_char),
                quote(*argv.offset(1 as libc::c_int as isize)),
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
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    gettext(b"invalid number\0" as *const u8 as *const libc::c_char),
                    quote(*argv.offset(1 as libc::c_int as isize)),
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
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    gettext(b"invalid number\0" as *const u8 as *const libc::c_char),
                    quote(*argv.offset(1 as libc::c_int as isize)),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    }
    from_start = t_from_start;
    count_lines = t_count_lines;
    forever = t_forever;
    return 1 as libc::c_int != 0;
}