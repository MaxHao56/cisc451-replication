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
fn xdectoumax(
    n_str: *const libc::c_char,
    min: libc::uintmax_t,
    max: libc::uintmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> libc::uintmax_t {
    xnumtoumax(n_str, 10, min, max, suffixes, err, err_exit)
}
#[no_mangle]
fn xnumtoumax(
    n_str: *const libc::c_char,
    base: libc::c_int,
    min: libc::uintmax_t,
    max: libc::uintmax_t,
    suffixes: *const libc::c_char,
    err: *const libc::c_char,
    err_exit: libc::c_int,
) -> libc::uintmax_t {
    let mut s_err: strtol_error = LONGINT_OK;
    let mut tnum: libc::uintmax_t = 0;

    unsafe {
        s_err = xstrtoumax(n_str, std::ptr::null_mut(), base, &mut tnum, suffixes);

        if s_err as libc::c_uint == LONGINT_OK as libc::c_int as libc::c_uint {
            if tnum < min || max < tnum {
                s_err = LONGINT_OVERFLOW;
                if tnum > (2147483647 / 2) as libc::uintmax_t {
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
            let err_status = if err_exit != 0 { err_exit } else { 1 };
            error(
                err_status,
                if *__errno_location() == 22 {
                    0
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                err,
                quote(n_str),
            );
            if err_status != 0 {
                std::process::exit(err_status);
            }
        }
    }
    tnum
}
