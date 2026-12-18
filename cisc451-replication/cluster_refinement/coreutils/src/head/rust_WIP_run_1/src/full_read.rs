use ::libc;
extern "C" {
    fn safe_read(fd: libc::c_int, buf: *mut libc::c_void, count: size_t) -> size_t;
    fn __errno_location() -> *mut libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn full_read(fd: i32, buf: *mut u8, count: usize) -> usize {
    let mut total: usize = 0;
    let mut ptr: *mut u8 = buf;
    let mut remaining = count;

    while remaining > 0 {
        let n_rw_raw = unsafe { safe_read(fd, ptr as *mut libc::c_void, remaining as size_t) };
        let n_rw = n_rw_raw as usize;

        if n_rw_raw == usize::MAX as u64 {
            break;
        }

        if n_rw == 0 {
            unsafe {
                *__errno_location() = 0;
            }
            break;
        } else {
            total = total.wrapping_add(n_rw);
            ptr = unsafe { ptr.offset(n_rw as isize) };
            remaining = remaining.wrapping_sub(n_rw);
        }
    }
    total
}
