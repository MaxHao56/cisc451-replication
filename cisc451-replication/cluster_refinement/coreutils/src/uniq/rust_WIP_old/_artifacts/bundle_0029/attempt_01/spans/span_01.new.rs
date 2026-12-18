fn protect_fd(fd: libc::c_int) -> bool {
    let value = unsafe {
        open(
            b"/dev/null\0".as_ptr() as *const libc::c_char,
            0,
        )
    };
    if value != fd {
        if 0 <= value {
            unsafe {
                close(value);
                *__errno_location() = 9;
            }
 