pub fn proper_name_lite(
    name_ascii: *const libc::c_char,
    name_utf8: *const libc::c_char,
) -> *const libc::c_char {
    let translation = unsafe { gettext(name_ascii) };
    if translation != name_ascii as *mut libc::c_char {
        translation
    } else if unsafe {
        c_strcasecmp(
            locale_charset(),
            b"UTF-8\0" as *const u8 as *const libc::c_char,
        )
    } == 0
    {
        name_utf8
    } else {
 