pub unsafe extern "C" fn close_stream(stream: *mut FILE) -> libc::c_int {
    let some_pending: bool = unsafe { __fpending(stream) != 0 };
    let prev_fail: bool = unsafe { ferror_unlocked(stream) != 0 };
    let fclose_fail: bool = unsafe { rpl_fclose(stream) != 0 };
    if prev_fail
        || fclose_fail
            && (some_pending
                || unsafe { *__errno_location() != 9 })
    {
        if !fclose_fail {
            unsafe { *__errno_location() = 0 };
        }
        return -1;
    }
    return 0;
}