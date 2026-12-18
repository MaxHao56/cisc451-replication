use ::libc;
extern "C" {
    fn c_strcasecmp(s1: *const libc::c_char, s2: *const libc::c_char) -> libc::c_int;
    fn gettext(__msgid: *const libc::c_char) -> *mut libc::c_char;
    fn locale_charset() -> *const libc::c_char;
}
#[no_mangle]
fn proper_name_lite(name_ascii: *const i8, name_utf8: *const i8) -> *const i8 {
    unsafe {
        let translation = gettext(name_ascii);
        if translation != name_ascii as *mut i8 {
            translation
        } else if c_strcasecmp(
            locale_charset(),
            b"UTF-8\0".as_ptr() as *const i8,
        ) == 0 {
            name_utf8
        } else {
            name_ascii
        }
    }
}
