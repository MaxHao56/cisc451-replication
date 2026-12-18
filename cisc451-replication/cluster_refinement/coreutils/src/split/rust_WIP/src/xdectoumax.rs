use ::libc;
extern "C" {
    fn quote(arg: *const libc::c_char) -> *const libc::c_char;
    fn __errno_location() -> *mut libc::c_int;
    fn error(
        __status: libc::c_int,
        __errnum: libc::c_int,
        __format: *const libc::c_char,
        _: ...
    );
    fn xstrtoumax(
        _: *const libc::c_char,
        _: *mut *mut libc::c_char,
        _: libc::c_int,
        _: *mut uintmax_t,
        _: *const libc::c_char,
    ) -> strtol_error;
}
pub type __uintmax_t = libc::c_ulong;
pub type uintmax_t = __uintmax_t;
pub const LONGINT_OK: strtol_error = 0;
pub type strtol_error = libc::c_uint;
pub const LONGINT_INVALID: strtol_error = 4;
pub const LONGINT_INVALID_SUFFIX_CHAR_WITH_OVERFLOW: strtol_error = 3;
pub const LONGINT_INVALID_SUFFIX_CHAR: strtol_error = 2;
pub const LONGINT_OVERFLOW: strtol_error = 1;
#[no_mangle]
pub fn xdectoumax(
    n_str: *const libc::c_char,
    min: uintmax_t,
    max: uintmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> uintmax_t {
    xnumtoumax(n_str, 10, min, max, suffixes, err, err_exit)
}
#[no_mangle]
pub fn xnumtoumax(
    n_str: *const libc::c_char,
    base: libc::c_int,
    min: uintmax_t,
    max: uintmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> uintmax_t {
    let mut s_err: strtol_error = LONGINT_OK;
    let mut tnum: uintmax_t = 0;
    unsafe {
        s_err = xstrtoumax(n_str, std::ptr::null_mut(), base, &mut tnum, suffixes);
    }
    if s_err as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint {
        if tnum < min || max < tnum {
            s_err = LONGINT_OVERFLOW;
            if tnum > (2147483647 / 2) as libc::c_ulong {
                unsafe { *__errno_location() = 75 };
            } else {
                unsafe { *__errno_location() = 34 };
            }
        }
    } else if s_err as libc::c_uint == LONGINT_OVERFLOW as libc::c_int as libc::c_uint {
        unsafe { *__errno_location() = 75 };
    } else if s_err as libc::c_uint
        == LONGINT_INVALID_SUFFIX_CHAR_WITH_OVERFLOW as libc::c_int as libc::c_uint
    {
        unsafe { *__errno_location() = 0 };
    }
    if s_err as libc::c_uint != LONGINT_OK as libc::c_int as libc::c_uint {
        if 0 != 0 {
            unsafe {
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
            }
            if (if err_exit != 0 { err_exit } else { 1 }) != 0 {
                unreachable!();
            }
        } else {
            let __errstatus: libc::c_int = if err_exit != 0 {
                err_exit
            } else {
                1
            };
            unsafe {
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
            }
            if __errstatus != 0 {
                unreachable!();
            }
            let __errstatus: libc::c_int = if err_exit != 0 {
                err_exit
            } else {
                1
            };
            unsafe {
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
            }
            if __errstatus != 0 {
                unreachable!();
            }
        };
        unreachable!();
    }
    tnum
}
