unsafe extern "C" fn different(
    old: *mut libc::c_char,
    new: *mut libc::c_char,
    oldlen: idx_t,
    newlen: idx_t,
) -> bool {
    if ignore_case {
        oldlen != newlen
            || memcasecmp(
                old as *const libc::c_void,
                new as *const libc::c_void,
                oldlen as size_t,
            ) != 0
    } else {
        oldlen != newlen
            || memcmp(
                old as *const libc::c_void,
                new as *const libc::c_void,
                oldlen as libc::c_ulong,
            ) != 0
    }
}