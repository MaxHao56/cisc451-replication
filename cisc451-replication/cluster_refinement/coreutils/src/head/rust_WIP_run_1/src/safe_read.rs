use ::libc;
extern "C" {
    fn read(__fd: libc::c_int, __buf: *mut libc::c_void, __nbytes: size_t) -> ssize_t;
    fn __errno_location() -> *mut libc::c_int;
}
pub type size_t = libc::c_ulong;
pub type ssize_t = __ssize_t;
pub type __ssize_t = libc::c_long;
pub const SYS_BUFSIZE_MAX: C2RustUnnamed = 2146435072;
pub type C2RustUnnamed = libc::c_uint;
#[no_mangle]
fn safe_read(fd: libc::c_int, buf: *mut libc::c_void, mut count: usize) -> usize {
    loop {
        let result = unsafe { read(fd, buf, count.try_into().unwrap()) };
        if result >= 0 {
            return result as usize;
        } else {
            let errno = unsafe { *__errno_location() };
            if errno == 4 {
                continue;
            }
            if errno == 22 && (SYS_BUFSIZE_MAX as usize) < count {
                count = SYS_BUFSIZE_MAX as usize;
            } else {
                return result as usize;
            }
        }
    }
}
