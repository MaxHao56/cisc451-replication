pub unsafe extern "C" fn get_stat_atime_ns(mut st: *const stat) -> libc::c_long {
    return (*st).st_atim.tv_nsec;
}