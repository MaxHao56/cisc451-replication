pub unsafe fn fdadvise(fd: libc::c_int, offset: off_t, len: off_t, advice: fadvice_t) {
    posix_fadvise(fd, offset, len, advice as libc::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn fadvise(mut fp: *mut FILE, mut advice: fadvice_t) {
    if !fp.is_null() {
        fdadvise(
 