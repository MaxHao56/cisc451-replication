pub unsafe extern "C" fn fpurge(mut fp: *mut FILE) -> libc::c_int {
    __fpurge(fp);
    0
}