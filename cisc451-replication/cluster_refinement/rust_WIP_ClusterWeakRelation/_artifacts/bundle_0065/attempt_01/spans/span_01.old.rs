pub unsafe extern "C" fn fdadvise(
    mut fd: libc::c_int,
    mut offset: off_t,
    mut len: off_t,
    mut advice: fadvice_t,
) {
    posix_fadvise(fd, offset, len, advice as libc::c_int);
}