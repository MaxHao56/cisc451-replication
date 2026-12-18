pub unsafe extern "C" fn fd_reopen(
    mut desired_fd: libc::c_int,
    mut file: *const libc::c_char,
    mut flags: libc::c_int,
    mut mode: mode_t,
) -> libc::c_int {
    let mut fd: libc::c_int = open(file, flags, mode);
    if fd == desired_fd || fd < 0 as libc::c_int {
        return fd
    } else {
        let mut fd2: libc::c_int = dup2(fd, desired_fd);
        let mut saved_errno: libc::c_int = *__errno_location();
        close(fd);
        *__errno_location() = saved_errno;
        return fd2;
    };
}