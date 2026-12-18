pub fn rpl_fclose(mut fp: *mut FILE) -> libc::c_int {
    let mut saved_errno: libc::c_int = 0;
    let mut fd: libc::c_int = 0;
    let mut result: libc::c_int = 0;

    fd = unsafe { fileno(fp) };
    if fd < 0 {
        return unsafe { fclose(fp) };
    }

    if unsafe { __freading(fp) != 0 }
        && unsafe { lseek(fd, 0, 1) } == -1
        && unsafe { rpl_fflush(fp) } != 0
    {
        saved_errno = unsafe { *__errno_location() };
    }

    result = unsafe { fclose(fp) };

    if saved_errno != 0 {
 