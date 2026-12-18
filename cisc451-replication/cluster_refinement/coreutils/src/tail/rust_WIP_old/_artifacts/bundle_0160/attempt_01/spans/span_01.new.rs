unsafe extern "C" fn timespec_cmp(a: timespec, b: timespec) -> libc::c_int {
    2 * ((a.tv_sec > b.tv_sec) as libc::c_int - (a.tv_sec < b.tv_sec) as libc::c_int)
        + ((a.tv_nsec > b.tv_nsec) as libc::c_int - (a.tv_nsec < b.tv_nsec) as libc::c_int)
}
#[inline]
u