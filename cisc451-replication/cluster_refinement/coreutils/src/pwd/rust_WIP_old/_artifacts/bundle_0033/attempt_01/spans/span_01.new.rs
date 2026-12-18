pub unsafe extern "C" fn xstrdup(string: *const libc::c_char) -> *mut libc::c_char {
    xmemdup(
        string as *const libc::c_void,
        (strlen(string)).wrapping_add(1),
    ) as *mut libc::c_char
}