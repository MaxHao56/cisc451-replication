unsafe extern "C" fn protect_fd(mut fd: libc::c_int) -> bool {
    let mut value: libc::c_int = open(
        b"/dev/null\0" as *const u8 as *const libc::c_char,
        0 as libc::c_int,
    );
    if value != fd {
        if 0 as libc::c_int <= value {
            close(value);
            *__errno_location() = 9 as libc::c_int;
        }
        return 0 as libc::c_int != 0;
    }
    return 1 as libc::c_int != 0;
}