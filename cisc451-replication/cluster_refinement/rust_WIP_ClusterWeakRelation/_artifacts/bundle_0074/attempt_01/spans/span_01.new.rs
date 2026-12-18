pub unsafe extern "C" fn xnumtoimax(
    mut n_str: *const libc::c_char,
    mut base: libc::c_int,
    mut min: intmax_t,
    mut max: intmax_t,
    mut suffixes: *const libc::c_char,
    mut err: *const libc::c_char,
    mut err_exit: libc::c_int,
) -> intmax_t {
    let mut s_err: strtol_error = LONGINT_OK;
    let mut tnum: intmax_t = 0;
    s_err = xstrtoimax(n_str, std::ptr::null_mut(), base, &mut tnum, suffixes);
    if s_err as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint {
        if tnum < min || max < tnum {
            s_err = LONGINT_OVERFLOW;
            if tnum > (i32::MAX / 2) as intmax_t {
                *__errno_location() = 75;
            } else if tnum < (i32::MIN / 2) as intmax_t {
                *__errno_location() = 75;
            } else {
                *__errno_location() = 34;
            }
        }
    } else if s_err as libc::c_uint == LONGINT_OVERFLOW as libc::c_int as libc::c_uint {
        *__errno_location() = 75;
    } else if s_err as libc::c_uint
        == LONGINT_INVALID_SUFFIX_CHAR_WITH_OVERFLOW as libc::c_int as libc::c_uint
    {
        *__errno_location() = 0;
    }
    if s_err as libc::c_uint != LONGINT_OK as libc::c_int as libc::c_uint {
        if 0 != 0 {
            error(
                if err_exit != 0 { err_exit } else { 1 },
                if *__errno_location() == 22 {
                    0
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                err,
                quote(n_str),
            );
            if (if err_exit != 0 { err_exit } else { 1 }) != 0 {
                unreachable!();
            }
        } else {
            let __errstatus: libc::c_int = if err_exit != 0 {
                err_exit
            } else {
                1
            };
            error(
                __errstatus,
                if *__errno_location() == 22 {
                    0
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                err,
                quote(n_str),
            );
            if __errstatus != 0 {
                unreachable!();
            }
            let __errstatus: libc::c_int = if err_exit != 0 {
                err_exit
            } else {
                1
            };
            error(
                __errstatus,
                if *__errno_location() == 22 {
                    0
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                err,
                quote(n_str),
            );
            if __errstatus != 0 {
                unreachable!();
            }
        };
        unreachable!();
    }
    return tnum;
}
#[no_mangle]
pub unsafe extern "C" fn xdectoimax(
    n_str: *const libc::c_char,
    min: intmax_t,
    max: intmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> intmax_t {
    xnumtoimax(n_str, 10, min, max, suffixes, err, err_exit)
}