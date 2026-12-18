pub fn timespec_sign(a: timespec) -> libc::c_int {
    (a.tv_sec > 0) as libc::c_int
        - (a.tv_sec < 0) as libc::c_int
        + ((a.tv_sec == 0) as libc::c_int & (a.tv_nsec != 0) as libc::c_int)
}