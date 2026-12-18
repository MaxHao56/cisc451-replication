



use ::libc;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn xset_binary_mode(fd: libc::c_int, mode: libc::c_int) {
    if unsafe { set_binary_mode(fd, mode) } < 0 {
        xset_binary_mode_error();
    }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn xset_binary_mode_error() {}

#[inline]
fn set_binary_mode(fd: libc::c_int, mode: libc::c_int) -> libc::c_int {
    unsafe { __gl_setmode(fd, mode) }
}

#[inline]
fn __gl_setmode(_fd: i32, _mode: i32) -> i32 {
    0
}

