pub unsafe extern "C" fn get_stat_ctime(st: *const stat) -> timespec {
    (*st).st_ctim
}