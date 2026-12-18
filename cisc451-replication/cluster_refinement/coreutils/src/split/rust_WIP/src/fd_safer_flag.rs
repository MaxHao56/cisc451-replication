use ::libc;
extern "C" {
    fn dup_safer_flag(_: libc::c_int, _: libc::c_int) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
}
#[no_mangle]
pub fn fd_safer_flag(
    mut fd: libc::c_int,
    flag: libc::c_int,
) -> libc::c_int {
    if 0 <= fd && fd <= 2 {
        let f = unsafe { dup_safer_flag(fd, flag) };
        let e = unsafe { *__errno_location() };
        unsafe { close(fd) };
        unsafe { *__errno_location() = e };
        fd = f;
    }
    fd
}
