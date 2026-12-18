unsafe extern "C" fn rpl_fcntl_DUPFD(fd: libc::c_int, target: libc::c_int) -> libc::c_int {
    fcntl(fd, libc::F_DUPFD, target)
}
static mut have_dupfd_cloexec: libc::c_int = 0;
unsafe extern "C" fn rpl_fcntl_DUPFD_CLOEXEC(
    mut fd: libc::c_int,
    mut target: libc::c_int,
)