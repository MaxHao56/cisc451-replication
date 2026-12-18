unsafe extern "C" fn __gl_setmode(_fd: libc::c_int, _mode: libc::c_int) -> libc::c_int {
    0
}
#[inline]
unsafe extern "C" fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
 