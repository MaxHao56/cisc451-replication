pub unsafe extern "C" fn dup_safer_flag(
    fd: libc::c_int,
    flag: libc::c_int,
) -> libc::c_int {
    rpl_fcntl(
        fd,
        if flag & 0o2000000 != 0 {
            1030
        } else {
            0
        },
        2 + 1,
    )
}