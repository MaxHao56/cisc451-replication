unsafe extern "C" fn rpl_fcntl_DUPFD_CLOEXEC(
    mut fd: libc::c_int,
    mut target: libc::c_int,
) -> libc::c_int {
    let mut result: libc::c_int = 0;
    if 0 <= have_dupfd_cloexec {
        result = fcntl(fd, 1030, target);
        if 0 <= result || *__errno_location() != 22 {
            have_dupfd_cloexec = 1;
        } else {
            result = rpl_fcntl_DUPFD(fd, target);
            if result >= 0 {
                have_dupfd_cloexec = -1;
            }
        }
    } else {
        result = rpl_fcntl_DUPFD(fd, target);
    }
    if 0 <= result && have_dupfd_cloexec == -1 {
        let mut flags: libc::c_int = fcntl(result, 1);
        if flags < 0
            || fcntl(result, 2, flags | 1) == -1
        {
            let mut saved_errno: libc::c_int = *__errno_location();
            close(result);
            *__errno_location() = saved_errno;
            result = -1;
        }
    }
    return result;
}
u