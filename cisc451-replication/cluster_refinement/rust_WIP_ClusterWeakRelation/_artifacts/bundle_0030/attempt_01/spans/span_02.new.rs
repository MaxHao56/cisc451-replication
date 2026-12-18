pub unsafe extern "C" fn ireallocarray(
    mut p: *mut libc::c_void,
    mut n: idx_t,
    mut s: idx_t,
) -> *mut libc::c_void {
    if (n as u64) <= (u64::MAX) && (s as u64) <= (u64::MAX) {
        let mut nx: size_t = n as size_t;
        let mut sx: size_t = s as size_t;
        if n == 0 || s == 0 {
            sx = 1 as size_t;
            nx = sx;
        }
        p = reallocarray(p, nx, sx);
        return p;
    } else {
        return _gl_alloc_nomem();
    }
}
#[no_mangle]
#[inline]
#