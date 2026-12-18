pub unsafe extern "C" fn get_stat_atime(st: *const stat) -> timespec {
    (*st).st_atim
}