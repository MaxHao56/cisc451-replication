pub fn fpurge(fp: *mut FILE) -> libc::c_int {
    unsafe { __fpurge(fp) };
    0
}