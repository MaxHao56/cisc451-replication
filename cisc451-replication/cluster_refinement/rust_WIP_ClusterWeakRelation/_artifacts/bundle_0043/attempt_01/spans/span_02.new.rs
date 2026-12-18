pub unsafe fn fpurge(fp: *mut FILE) -> libc::c_int {
    __fpurge(fp);
    0
}