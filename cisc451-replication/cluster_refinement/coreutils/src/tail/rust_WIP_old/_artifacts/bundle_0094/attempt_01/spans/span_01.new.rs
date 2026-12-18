unsafe extern "C" fn fwait_for_nonblocking_write(mut f: *mut FILE) -> bool {
    if !(*__errno_location() == 11
        || *__errno_location() == 11)
    {
        return false;
    }
    let mut fd: libc::c_int = fileno(f);
    if fd != -1 {
        if iopoll_internal(
            -1,
            fd,
            true,
            false,
        ) != 0
        {
            clearerr_unlocked(f);
            return true;
        }
    }
    *__errno_location() = 11;
    return false;
}