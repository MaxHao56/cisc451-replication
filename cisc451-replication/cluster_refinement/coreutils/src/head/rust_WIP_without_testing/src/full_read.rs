use ::libc;
extern "C" {
    fn safe_read(fd: libc::c_int, buf: *mut libc::c_void, count: size_t) -> size_t;
    fn __errno_location() -> *mut libc::c_int;
}
pub type size_t = libc::c_ulong;
#[no_mangle]
pub fn full_read(fd: i32, buf: *mut libc::c_void, count: usize) -> usize {
    let mut total: usize = 0;
    let mut ptr: *mut libc::c_char = buf as *mut libc::c_char;
    let mut remaining_count = count;

    while remaining_count > 0 {
        let n_rw = unsafe { safe_read(fd, ptr as *mut libc::c_void, remaining_count as size_t) };

        if n_rw == size_t::MAX {
            break;
        }

        if n_rw == 0 {
            unsafe {
                *__errno_location() = 0;
            }
            break;
        } else {
            total = total.wrapping_add(n_rw as usize);
            unsafe {
                ptr = ptr.offset(n_rw as isize);
            }
            remaining_count = remaining_count.wrapping_sub(n_rw as usize);
        }
    }

    total
}
