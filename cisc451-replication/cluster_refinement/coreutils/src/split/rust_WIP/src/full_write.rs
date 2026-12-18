use ::libc;
extern "C" {
    fn __errno_location() -> *mut libc::c_int;
    fn safe_write(fd: libc::c_int, buf: *const libc::c_void, count: size_t) -> size_t;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn full_write(fd: libc::c_int, buf: *const libc::c_void, count: usize) -> usize {
    let mut total: usize = 0;
    let mut ptr = buf as *const libc::c_char;
    let mut remaining = count;

    while remaining > 0 {
        let n_rw = unsafe { safe_write(fd, ptr as *const libc::c_void, remaining as size_t) };

        if n_rw == usize::MAX as size_t {
            break;
        }

        if n_rw == 0 {
            unsafe {
                *__errno_location() = 28;
            }
            break;
        } else {
            total = total.wrapping_add(n_rw as usize);
            ptr = unsafe { ptr.add(n_rw as usize) };
            remaining = remaining.wrapping_sub(n_rw as usize);
        }
    }

    total
}
