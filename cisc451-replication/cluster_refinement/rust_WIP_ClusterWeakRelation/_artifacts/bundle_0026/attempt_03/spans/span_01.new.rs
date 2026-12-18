pub unsafe extern "C" fn full_write(
    mut fd: libc::c_int,
    mut buf: *const libc::c_void,
    mut count: size_t,
) -> size_t {
    let mut total: size_t = 0;
    let mut ptr: *const libc::c_char = buf as *const libc::c_char;
    while count > 0 {
        let n_rw: size_t = safe_write(fd, ptr as *const libc::c_void, count);
        if n_rw == size_t::MAX {
            break;
        }
        if n_rw == 0 {
            *__errno_location() = 28;
            break;
        } else {
            total = total.wrapping_add(n_rw);
            ptr = ptr.offset(n_rw as isize);
            count = count.wrapping_sub(n_rw);
        }
    }
    return total;
}