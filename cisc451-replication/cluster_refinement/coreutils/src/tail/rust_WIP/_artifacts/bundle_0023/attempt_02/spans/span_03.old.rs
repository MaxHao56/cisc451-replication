unsafe extern "C" fn fwait_for_nonblocking_write(mut f: *mut FILE) -> bool {
    if !(*__errno_location() == 11 as libc::c_int
        || *__errno_location() == 11 as libc::c_int)
    {
        return 0 as libc::c_int != 0;
    }
    let mut fd: libc::c_int = fileno(f);
    if !(fd == -(1 as libc::c_int)) {
        if !(iopoll_internal(
            -(1 as libc::c_int),
            fd,
            1 as libc::c_int != 0,
            0 as libc::c_int != 0,
        ) != 0 as libc::c_int)
        {
            clearerr_unlocked(f);
            return 1 as libc::c_int != 0;
        }
    }
    *__errno_location() = 11 as libc::c_int;
    return 0 as libc::c_int != 0;
}