use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn open(__file: *const libc::c_char, __oflag: libc::c_int, _: ...) -> libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
    fn dup2(__fd: libc::c_int, __fd2: libc::c_int) -> libc::c_int;
}
pub type __mode_t = libc::c_uint;
pub type mode_t = __mode_t;
#[no_mangle]
pub fn fd_reopen(desired_fd: libc::c_int, file: *const libc::c_char, flags: libc::c_int, mode: mode_t) -> libc::c_int {
    unsafe {
        let fd = open(file, flags, mode);
        if fd == desired_fd || fd < 0 {
            return fd;
        } else {
            let fd2 = dup2(fd, desired_fd);
            let saved_errno = *__errno_location();
            close(fd);
            *__errno_location() = saved_errno;
            return fd2;
        }
    }
}
