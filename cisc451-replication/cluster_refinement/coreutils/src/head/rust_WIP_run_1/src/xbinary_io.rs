use ::libc;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn xset_binary_mode(fd: i32, mode: i32) {
    if unsafe { set_binary_mode(fd, mode) } < 0 {
        xset_binary_mode_error();
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn xset_binary_mode_error() {}
#[inline]
fn set_binary_mode(mut fd: i32, mut mode: i32) -> i32 {
    __gl_setmode(fd, mode)
}
#[inline]
fn __gl_setmode(mut _fd: i32, mut _mode: i32) -> i32 {
    0
}
