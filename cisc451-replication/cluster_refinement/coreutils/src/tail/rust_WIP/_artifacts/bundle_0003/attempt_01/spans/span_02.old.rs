pub unsafe extern "C" fn make_timespec(mut s: time_t, mut ns: libc::c_long) -> timespec {
    return {
        let mut init = timespec { tv_sec: s, tv_nsec: ns };
        init
    };
}