pub unsafe extern "C" fn locale_charset() -> *const libc::c_char {
    let mut codeset: *const libc::c_char = std::ptr::null();
    codeset = nl_langinfo(CODESET as libc::c_int);
    if codeset.is_null() {
        codeset = b"\0".as_ptr() as *const libc::c_char;
    }
    if *codeset.offset(0) as libc::c_int == '\0' as i32 {
        codeset = b"ASCII\0".as_ptr() as *const libc::c_char;
    }
    return codeset;
}