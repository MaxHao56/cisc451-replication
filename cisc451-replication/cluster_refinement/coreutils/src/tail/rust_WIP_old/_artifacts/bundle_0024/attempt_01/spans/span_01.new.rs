pub unsafe extern "C" fn get_stat_atime_ns(st: *const stat) -> libc::c_long {
    (*st).st_atim.tv_nsec
}