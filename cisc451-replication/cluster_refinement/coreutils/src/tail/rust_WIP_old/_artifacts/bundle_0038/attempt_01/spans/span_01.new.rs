pub unsafe extern "C" fn get_stat_mtime(st: *const stat) -> timespec {
    (*st).st_mtim
}