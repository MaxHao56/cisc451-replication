unsafe extern "C" fn parse_obsolete_option(
    mut argc: libc::c_int,
    mut argv: *const *mut libc::c_char,
    mut n_units: *mut uintmax_t,
) -> bool {
    let mut p: *const libc::c_char = std::ptr::null();
    let mut n_string: *const libc::c_char = std::ptr::null();
    let mut n_string_end: *const libc::c_char = std::ptr::null();
    let mut default_count: libc::c_int = 10;
    let mut t_from_start: bool = false;
    let mut t_count_lines: bool = true;
    let mut t_forever: bool = false;

    if !(argc == 2
        || argc == 3
            && !((*(*argv.offset(2 as isize)).offset(0 as isize) as libc::c_int == '-' as i32)
                && (*(*argv.offset(2 as isize)).offset(1 as isize) as libc::c_int != 0))
        || 3 <= argc && argc <= 4
            && strcmp(
                *argv.offset(2 as isize),
                b"--\0" as *const u8 as *const libc::c_char,
            ) == 0)
    {
        return false;
    }

    let mut posix_ver: libc::c_int = posix2_version();
    let mut obsolete_usage: bool = posix_ver < 200112;
    let mut traditional_usage: bool = obsolete_usage || 200809 <= posix_ver;

    p = *argv.offset(1 as isize);
    let fresh5 = p;
    p = p.offset(1);

    match *fresh5 as libc::c_int {
        43 => {
            if !traditional_usage {
                return false;
            }
            t_from_start = true;
        }
        45 => {
            if !obsolete_usage
                && *p.offset(if *p.offset(0 as isize) as libc::c_int == 'c' as i32 {
                    1
                } else {
                    0
                } as isize)
                    == 0
            {
                return false;
            }
            t_from_start = false;
        }
        _ => return false,
    }

    n_string = p;
    while (*p as libc::c_uint).wrapping_sub('0' as i32 as libc::c_uint) <= 9 {
        p = p.offset(1);
    }
    n_string_end = p;

    let mut current_block_19: u64;
    match *p as libc::c_int {
        98 => {
            default_count *= 512;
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
            t_count_lines = false;
            current_block_19 = 7044594549367080378;
        }
        _ => {}
    }

    match current_block_19 {
        7044594549367080378 => {
            p = p.offset(1);
        }
        _ => {}
    }

    if *p as libc::c_int == 'f' as i32 {
        t_forever = true;
        p = p.offset(1);
    }

    if *p != 0 {
        return false;
    }

    if n_string == n_string_end {
        *n_units = default_count as uintmax_t;
    } else if xstrtoumax(
        n_string,
        std::ptr::null_mut(),
        10,
        n_units,
        b"b\0" as *const u8 as *const libc::c_char,
    ) as libc::c_uint
        & !(LONGINT_INVALID_SUFFIX_CHAR as libc::c_int) as libc::c_uint
        != LONGINT_OK as libc::c_int as libc::c_uint
    {
        if false {
            error(
                1,
                *__errno_location(),
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                gettext(b"invalid number\0" as *const u8 as *const libc::c_char),
                quote(*argv.offset(1 as isize)),
            );
            unreachable!();
        } else {
            let __errstatus: libc::c_int = 1;
            error(
                __errstatus,
                *__errno_location(),
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                gettext(b"invalid number\0" as *const u8 as *const libc::c_char),
                quote(*argv.offset(1 as isize)),
            );
            unreachable!();
        };
    }

    from_start = t_from_start;
    count_lines = t_count_lines;
    forever = t_forever;

    return true;
}
unsafe extern "C" fn parse_options(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
    mut n_units: *mut uintmax_t,
    mut header_mode: *mut header_mode,
    mut sleep_interval: *mut libc::c_double,
) {
    let mut c: libc::c_int = 0;
    loop {
        c = getopt_long(
            argc,
            argv,
            b"c:n:fFqs:vz0123456789\0" as *const u8 as *const libc::c_char,
 