use ::libc;
extern "C" {
    pub type __locale_data;
    fn newlocale(
        __category_mask: libc::c_int,
        __locale: *const libc::c_char,
        __base: locale_t,
    ) -> locale_t;
    fn strtod_l(
        __nptr: *const libc::c_char,
        __endptr: *mut *mut libc::c_char,
        __loc: locale_t,
    ) -> libc::c_double;
}
pub type locale_t = __locale_t;
pub type __locale_t = *mut __locale_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const libc::c_ushort,
    pub __ctype_tolower: *const libc::c_int,
    pub __ctype_toupper: *const libc::c_int,
    pub __names: [*const libc::c_char; 13],
}
static mut c_locale_cache: locale_t = 0 as *const __locale_struct
    as *mut __locale_struct;
fn c_locale() -> locale_t {
    static mut C_LOCALE_CACHE: locale_t = 0 as *mut __locale_struct;
    unsafe {
        if C_LOCALE_CACHE.is_null() {
            let mask = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 11) | (1 << 12);
            let c_str = b"C\0".as_ptr() as *const libc::c_char;
            let new_locale = newlocale(mask, c_str, 0 as locale_t);
            ::core::ptr::write_volatile(&mut C_LOCALE_CACHE, new_locale);
        }
        C_LOCALE_CACHE
    }
}
#[no_mangle]
pub fn c_strtod(nptr: *const libc::c_char, endptr: *mut *mut libc::c_char) -> libc::c_double {
    unsafe {
        let mut r: libc::c_double = 0.0;
        let mut locale: locale_t = c_locale();
        if locale.is_null() {
            if !endptr.is_null() {
                *endptr = nptr as *mut libc::c_char;
            }
            return 0.0;
        }
        r = strtod_l(nptr, endptr, locale);
        r
    }
}
