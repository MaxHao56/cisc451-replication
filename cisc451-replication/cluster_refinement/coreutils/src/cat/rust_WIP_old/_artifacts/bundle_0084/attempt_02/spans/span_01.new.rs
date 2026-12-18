pub fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
    unsafe { __gl_setmode(fd, mode) }
}
#[no_mangle]
#[inline]
#