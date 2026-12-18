pub fn locale_charset() -> *const libc::c_char {
    let codeset_ptr = unsafe { nl_langinfo(CODESET as i32) };

    if codeset_ptr.is_null() {
        return b"\0".as_ptr() as *const libc::c_char;
    }

    if unsafe { *codeset_ptr.offset(0) } == 0 {
        return b"ASCII\0".as_ptr() as *const libc::c_char;
    }

