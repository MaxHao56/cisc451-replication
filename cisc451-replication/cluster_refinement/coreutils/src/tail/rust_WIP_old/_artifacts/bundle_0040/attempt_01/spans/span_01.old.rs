pub unsafe extern "C" fn timespectod(mut a: timespec) -> libc::c_double {
    return a.tv_sec as libc::c_double + a.tv_nsec as libc::c_double / 1e9f64;
}