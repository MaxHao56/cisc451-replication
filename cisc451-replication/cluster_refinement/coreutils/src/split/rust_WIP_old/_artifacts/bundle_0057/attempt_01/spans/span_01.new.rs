pub unsafe extern "C" fn dup_safer(fd: libc::c_int) -> libc::c_int {
    rpl_fcntl(fd, 0, libc::F_DUPFD)
}