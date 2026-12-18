pub unsafe extern "C" fn xnumtoumax(
    mut n_str: *const libc::c_char,
    mut base: libc::c_int,
    mut min: uintmax_t,
    mut max: uintmax_t,
    mut suffixes: *const libc::c_char,
    mut err: *const libc::c_char,
    mut err_exit: libc::c_int,
) -> uintmax_t {
    let mut s_err: strtol_error = LONGINT_OK;
    let mut tnum: uintmax_t = 0;
    s_err = xstrtoumax(n_str, 0 as *mut *mut libc::c_char, base, &mut tnum, suffixes);
    if s_err as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint {
        if tnum < min || max < tnum {
            s_err = LONGINT_OVERFLOW;
            if tnum > (2147483647 as libc::c_int / 2 as libc::c_int) as libc::c_ulong {
                *__errno_location() = 75 as libc::c_int;
            } else {
                *__errno_location() = 34 as libc::c_int;
            }
        }
    } else if s_err as libc::c_uint == LONGINT_OVERFLOW as libc::c_int as libc::c_uint {
        *__errno_location() = 75 as libc::c_int;
    } else if s_err as libc::c_uint
        == LONGINT_INVALID_SUFFIX_CHAR_WITH_OVERFLOW as libc::c_int as libc::c_uint
    {
        *__errno_location() = 0 as libc::c_int;
    }
    if s_err as libc::c_uint != LONGINT_OK as libc::c_int as libc::c_uint {
        if 0 != 0 {
            error(
                if err_exit != 0 { err_exit } else { 1 as libc::c_int },
                if *__errno_location() == 22 as libc::c_int {
                    0 as libc::c_int
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                err,
                quote(n_str),
            );
            if (if err_exit != 0 { err_exit } else { 1 as libc::c_int })
                != 0 as libc::c_int
            {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = if err_exit != 0 {
                    err_exit
                } else {
                    1 as libc::c_int
                };
                error(
                    __errstatus,
                    if *__errno_location() == 22 as libc::c_int {
                        0 as libc::c_int
                    } else {
                        *__errno_location()
                    },
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    err,
                    quote(n_str),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = if err_exit != 0 {
                    err_exit
                } else {
                    1 as libc::c_int
                };
                error(
                    __errstatus,
                    if *__errno_location() == 22 as libc::c_int {
                        0 as libc::c_int
                    } else {
                        *__errno_location()
                    },
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    err,
                    quote(n_str),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        unreachable!();
    }
    return tnum;
}