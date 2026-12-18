pub unsafe extern "C" fn fclose_wait(mut f: *mut FILE) -> bool {
    while !(fflush_unlocked(f) == 0 as libc::c_int) {
        if !fwait_for_nonblocking_write(f) {
            break;
        }
    }
    return rpl_fclose(f) == 0 as libc::c_int;
}