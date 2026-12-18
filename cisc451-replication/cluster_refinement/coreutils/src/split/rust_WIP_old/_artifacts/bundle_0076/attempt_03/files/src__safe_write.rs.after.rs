use ::libc;
extern "C" {
    fn write(__fd: libc::c_int, __buf: *const libc::c_void, __n: size_t) -> ssize_t;
    fn __errno_location() -> *mut libc::c_int;
}
pub type size_t = libc::c_ulong;
pub type ssize_t = __ssize_t;
pub type __ssize_t = libc::c_long;
pub const SYS_BUFSIZE_MAX: C2RustUnnamed = 2146435072;
pub type C2RustUnnamed = libc::c_uint;
#[no_mangle]
pub fn safe_write(fd: libc::c_int, buf: *const libc::c_void, mut count: size_t) -> size_t {
    loop {
        let result = unsafe { libc::write(fd, buf, count) };
        if result >= 0 {
            return result as size_t;
        } else {
            let errno = unsafe { *libc::__errno_location() };
            if errno == libc::EINTR {
                continue;
            }
            if errno == libc::EINVAL && (SYS_BUFSIZE_MAX as size_t) < count {
                count = SYS_BUFSIZE_MAX as size_t;
            } else {
                return result as size_t;
            }
        }
    }
}
