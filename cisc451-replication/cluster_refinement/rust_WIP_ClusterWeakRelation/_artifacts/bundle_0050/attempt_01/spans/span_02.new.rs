pub unsafe extern "C" fn close_stream(mut stream: *mut FILE) -> libc::c_int {
    let some_pending: bool = __fpending(stream) != 0 as libc::c_ulong;
    let prev_fail: bool = ferror_unlocked(stream) != 0;
    let fclose_fail: bool = rpl_fclose(stream) != 0;
    if prev_fail
        || fclose_fail
            && (some_pending
                || *__errno_location() != 9)
    {
        if !fclose_fail {
            *__errno_location() = 0;
        }
        return -(1 as libc::c_int);
    }
    return 0;
}