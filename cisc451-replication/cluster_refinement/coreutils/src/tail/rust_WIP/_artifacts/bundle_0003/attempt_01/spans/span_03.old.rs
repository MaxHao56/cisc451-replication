pub unsafe extern "C" fn timespec_sign(mut a: timespec) -> libc::c_int {
    return (a.tv_sec > 0 as libc::c_int as libc::c_long) as libc::c_int
        - (a.tv_sec < 0 as libc::c_int as libc::c_long) as libc::c_int
        + ((a.tv_sec == 0) as libc::c_int & (a.tv_nsec != 0) as libc::c_int);
}