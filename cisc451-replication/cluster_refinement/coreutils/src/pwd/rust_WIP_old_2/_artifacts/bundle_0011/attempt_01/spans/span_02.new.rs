pub unsafe extern "C" fn ireallocarray(
    p: *mut libc::c_void,
    n: idx_t,
    s: idx_t,
) -> *mut libc::c_void {
    if (n as u64 <= u64::MAX) && (s as u64 <= u64::MAX) {
        let mut nx = n as size_t;
        let mut sx = s as size_t;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        reallocarray(p, nx, sx)
    } else {
        _gl_alloc_nomem()
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
p