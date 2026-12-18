pub unsafe extern "C" fn icalloc(mut n: idx_t, mut s: idx_t) -> *mut libc::c_void {
    if usize::MAX < n as usize {
        if s != 0 {
            return _gl_alloc_nomem();
        }
        n = 0;
    }
    if usize::MAX < s as usize {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        s = 0;
    }
    return calloc(n as libc::c_ulong, s as libc::c_ulong);
}