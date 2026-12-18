unsafe extern "C" fn ireallocarray(
    mut p: *mut libc::c_void,
    mut n: idx_t,
    mut s: idx_t,
) -> *mut libc::c_void {
    if n as libc::c_ulong <= 18446744073709551615 && s as libc::c_ulong <= 18446744073709551615 {
        let mut nx: size_t = n as size_t;
        let mut sx: size_t = s as size_t;
        if n == 0 || s == 0 {
            sx = 1;
            nx = sx;
        }
        p = reallocarray(p, nx, sx);
        p
    } else {
        _gl_alloc_nomem()
    }
}
#[cold]
#[inline]
u