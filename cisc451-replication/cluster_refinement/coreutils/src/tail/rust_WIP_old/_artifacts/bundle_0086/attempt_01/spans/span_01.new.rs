pub fn get_stat_birthtime(_st: *const stat) -> timespec {
    timespec {
        tv_sec: -1,
        tv_nsec: -1,
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn get_stat_mtime(st: *const stat) -> timespec {
 