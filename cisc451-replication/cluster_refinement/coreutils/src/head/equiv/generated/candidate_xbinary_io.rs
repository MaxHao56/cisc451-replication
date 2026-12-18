use ::libc;
fn xset_binary_mode(fd: libc::c_int, mode: libc::c_int) {
    if unsafe { set_binary_mode(fd, mode) } < 0 {
        xset_binary_mode_error();
    }
}
fn xset_binary_mode_error() {}
fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
    __gl_setmode(fd, mode)
}
fn __gl_setmode(_fd: libc::c_int, _mode: libc::c_int) -> libc::c_int {
    0
}
