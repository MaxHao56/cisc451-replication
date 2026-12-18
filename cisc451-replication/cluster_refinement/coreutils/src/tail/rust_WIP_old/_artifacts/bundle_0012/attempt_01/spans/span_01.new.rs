pub unsafe extern "C" fn c_strtod(
    nptr: *const libc::c_char,
    endptr: *mut *mut libc::c_char,
) -> libc::c_double {
    let mut r: libc::c_double = 0.0;
    let locale: locale_t = c_locale();
    if locale.is_null() {
        if !endptr.is_null() {
            *endptr = nptr as *mut libc::c_char;
        }
        return 0.0;
    }
    r = strtod_l(nptr, endptr, locale);
    return r;
}