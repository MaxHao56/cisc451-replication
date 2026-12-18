unsafe extern "C" fn c_locale() -> locale_t {
    static mut C_LOCALE_CACHE: locale_t = std::ptr::null_mut();
    if C_LOCALE_CACHE.is_null() {
        let mask = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 11) | (1 << 12);
        let locale = newlocale(mask, b"C\0".as_ptr() as *const libc::c_char, std::ptr::null_mut());
        C_LOCALE_CACHE = locale;
    }
    C_LOCALE_CACHE
}
#[no_mangle]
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
 