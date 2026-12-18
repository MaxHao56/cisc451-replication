unsafe extern "C" fn gettext_quote(
    msgid: *const libc::c_char,
    s: quoting_style,
) -> *const libc::c_char {
    let mut translation: *const libc::c_char = gettext(msgid);
    let mut locale_code: *const libc::c_char = 0 as *const libc::c_char;
    if translation != msgid {
        return translation;
    }
    locale_code = locale_charset();
    if c_strcasecmp(locale_code, b"UTF-8\0" as *const u8 as *const libc::c_char) == 0 {
        return if *msgid.offset(0 as libc::c_int as isize) as libc::c_int == '`' as i32 {
            b"\xE2\x80\x98\0" as *const u8 as *const libc::c_char
        } else {
            b"\xE2\x80\x99\0" as *const u8 as *const libc::c_char
        };
    }
    if c_strcasecmp(locale_code, b"GB18030\0" as *const u8 as *const libc::c_char) == 0 {
        return if *msgid.offset(0 as libc::c_int as isize) as libc::c_int == '`' as i32 {
            b"\xA1\x07e\0" as *const u8 as *const libc::c_char
        } else {
            b"\xA1\xAF\0" as *const u8 as *const libc::c_char
        };
    }
    return if s as libc::c_uint == clocale_quoting_style as libc::c_int as libc::c_uint {
        b"\"\0" as *const u8 as *const libc::c_char
    } else {
        b"'\0" as *const u8 as *const libc::c_char
    };
}
unsafe extern "C" fn quotearg_buffer_restyled(
    mut buffer: *mut libc::c_char,
    mut buffersize: size_t,
 