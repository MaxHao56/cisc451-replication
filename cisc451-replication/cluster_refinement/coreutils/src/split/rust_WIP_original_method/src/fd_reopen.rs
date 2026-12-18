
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
pub fn fd_reopen(
    desired_fd: libc::c_int,
    file: &std::ffi::CStr,
    flags: libc::c_int,
    mode: libc::mode_t,
) -> libc::c_int {
    let file_path = file.as_ptr();
    let fd = unsafe { libc::open(file_path, flags, mode) };

    if fd == desired_fd || fd < 0 {
        return fd;
    } else {
        let fd2 = unsafe { libc::dup2(fd, desired_fd) };
        let saved_errno = unsafe { *libc::__errno_location() };
        unsafe { libc::close(fd) };
        unsafe { *libc::__errno_location() = saved_errno };
        return fd2;
    }
}

