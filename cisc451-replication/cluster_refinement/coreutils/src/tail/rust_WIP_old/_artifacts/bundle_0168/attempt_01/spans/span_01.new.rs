unsafe extern "C" fn make_timespec(s: time_t, ns: libc::c_long) -> timespec {
    timespec { tv_sec: s, tv_nsec: ns }
}
#[no_mangle]
pub unsafe extern "C" fn dtotimespec(mut sec: libc::c_double) -> timespec {
 