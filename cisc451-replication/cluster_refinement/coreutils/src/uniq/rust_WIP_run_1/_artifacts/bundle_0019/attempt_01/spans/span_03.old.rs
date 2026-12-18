pub unsafe extern "C" fn close_stream(mut stream: *mut FILE) -> libc::c_int {
    let some_pending: bool = __fpending(stream) != 0 as libc::c_int as libc::c_ulong;
    let prev_fail: bool = ferror_unlocked(stream) != 0 as libc::c_int;
    let fclose_fail: bool = rpl_fclose(stream) != 0 as libc::c_int;
    if prev_fail as libc::c_int != 0
        || fclose_fail as libc::c_int != 0
            && (some_pending as libc::c_int != 0
                || *__errno_location() != 9 as libc::c_int)
    {
        if !fclose_fail {
            *__errno_location() = 0 as libc::c_int;
        }
        return -(1 as libc::c_int);
    }
    return 0 as libc::c_int;
}