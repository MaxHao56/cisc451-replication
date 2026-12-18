pub unsafe extern "C" fn c_strtod(
    mut nptr: *const libc::c_char,
    mut endptr: *mut *mut libc::c_char,
) -> libc::c_double {
    let mut r: libc::c_double = 0.;
    let mut locale: locale_t = c_locale();
    if locale.is_null() {
        if !endptr.is_null() {
            *endptr = nptr as *mut libc::c_char;
        }
        return 0 as libc::c_int as libc::c_double;
    }
    r = strtod_l(nptr, endptr, locale);
    return r;
}