pub unsafe extern "C" fn fd_reopen(
    desired_fd: libc::c_int,
    file: *const libc::c_char,
    flags: libc::c_int,
    mode: mode_t,
) -> libc::c_int {
    let fd = open(file, flags, mode);
    if fd == desired_fd || fd < 0 {
        return fd;
    } else {
        let fd2 = dup2(fd, desired_fd);
        let saved_errno = *__errno_location();
        close(fd);
        *__errno_location() = saved_errno;
        return fd2;
    }
}