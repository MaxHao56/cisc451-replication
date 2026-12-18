pub unsafe extern "C" fn get_stat_mtime_ns(st: *const stat) -> libc::c_long {
    (*st).st_mtim.tv_nsec
}