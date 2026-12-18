pub unsafe extern "C" fn get_stat_ctime_ns(st: *const stat) -> libc::c_long {
    (*st).st_ctim.tv_nsec
}