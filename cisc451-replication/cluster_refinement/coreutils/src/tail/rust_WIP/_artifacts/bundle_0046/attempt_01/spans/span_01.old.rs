pub unsafe extern "C" fn get_stat_ctime_ns(mut st: *const stat) -> libc::c_long {
    return (*st).st_ctim.tv_nsec;
}