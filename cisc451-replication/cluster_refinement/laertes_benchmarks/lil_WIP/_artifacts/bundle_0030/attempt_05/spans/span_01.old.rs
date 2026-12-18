unsafe extern "C" fn strclone(mut s: *const std::os::raw::c_char)
 -> *mut std::os::raw::c_char {
    let mut len: size_t =
        strlen(s).wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong);
    let mut ns: *mut std::os::raw::c_char = malloc(len) as *mut std::os::raw::c_char;
    if ns.is_null() { return 0 as *mut std::os::raw::c_char }
    memcpy(ns as *mut std::os::raw::c_void, s as *const std::os::raw::c_void, len);
    return ns;
}