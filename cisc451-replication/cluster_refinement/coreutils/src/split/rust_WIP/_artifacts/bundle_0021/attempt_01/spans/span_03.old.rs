pub unsafe extern "C" fn fpurge(mut fp: *mut FILE) -> libc::c_int {
    __fpurge(fp);
    return 0 as libc::c_int;
}