pub fn xset_binary_mode(fd: libc::c_int, mode: libc::c_int) {
    unsafe {
        if set_binary_mode(fd, mode) < 0 {
            xset_binary_mode_error();
 