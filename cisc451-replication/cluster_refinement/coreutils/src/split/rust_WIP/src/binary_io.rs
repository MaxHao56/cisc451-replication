use ::libc;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn set_binary_mode(
    fd: libc::c_int,
    mode: libc::c_int,
) -> libc::c_int {
    __gl_setmode(fd, mode)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn __gl_setmode(
    _fd: libc::c_int,
    _mode: libc::c_int,
) -> libc::c_int {
    0
}
