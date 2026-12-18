pub fn make_timespec(s: time_t, ns: libc::c_long) -> timespec {
    timespec { tv_sec: s, tv_nsec: ns }
}
#[no_mangle]
#[inline]
#