use ::libc;
extern "C" {
    fn dup_safer(_: libc::c_int) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
}
#[no_mangle]
pub fn fd_safer(mut fd: libc::c_int) -> libc::c_int {
    if (0..=2).contains(&fd) {
        let mut f = unsafe { dup_safer(fd) };
        let mut e = unsafe { *__errno_location() };
        unsafe { close(fd) };
        unsafe { *__errno_location() = e };
        fd = f;
    }
    fd
}
