pub unsafe extern "C" fn get_stat_birthtime_ns(mut _st: *const stat) -> libc::c_long {
    return 0 as libc::c_int as libc::c_long;
}