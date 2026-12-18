pub unsafe extern "C" fn fclose_wait(mut f: *mut FILE) -> bool {
    while fflush_unlocked(f) != 0 {
        if !fwait_for_nonblocking_write(f) {
            break;
        }
    }
    rpl_fclose(f) == 0
}