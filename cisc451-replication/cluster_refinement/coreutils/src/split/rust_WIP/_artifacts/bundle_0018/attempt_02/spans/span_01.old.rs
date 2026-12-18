pub unsafe extern "C" fn dup_safer(mut fd: libc::c_int) -> libc::c_int {
    return rpl_fcntl(fd, 0 as libc::c_int, 2 as libc::c_int + 1 as libc::c_int);
}