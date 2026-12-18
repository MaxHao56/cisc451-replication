pub unsafe extern "C" fn locale_charset() -> *const libc::c_char {
    let mut codeset: *const libc::c_char = std::ptr::null();
    codeset = nl_langinfo(CODESET as i32);
    if codeset.is_null() {
        codeset = b"\0".as_ptr() as *const libc::c_char;
    }
    if !codeset.is_null() && *codeset.offset(0) == 0 {
        codeset = b"ASCII\0".as_ptr() as *const libc::c_char;
    }
    codeset
}