unsafe extern "C" fn rpl_fcntl_DUPFD(
    fd: libc::c_int,
    target: libc::c_int,
) -> libc::c_int {
    fcntl(fd, 0, target)
}
static mut have_dupfd_cloexec: libc::c_int = 0;
u