pub unsafe extern "C" fn fd_safer(mut fd: libc::c_int) -> libc::c_int {
    if (0..=2).contains(&fd) {
        let mut f = dup_safer(fd);
        let mut e = *__errno_location();
        close(fd);
        *__errno_location() = e;
        fd = f;
    }
    fd
}