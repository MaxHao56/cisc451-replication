use ::libc;
extern "C" {
    fn dup_safer(_: libc::c_int) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fd_safer(mut fd: libc::c_int) -> libc::c_int {
    if (0..=2).contains(&fd) {
        let mut f = dup_safer(fd);
        let mut e = *__errno_location();
        close(fd);
        *__errno_location() = e;
        fd = f;
    }
    fd
}
