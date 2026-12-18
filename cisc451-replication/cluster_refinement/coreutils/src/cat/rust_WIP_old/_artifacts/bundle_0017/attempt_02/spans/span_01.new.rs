pub fn icalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    if usize::MAX < n as usize {
        if s != 0 {
            unsafe { return _gl_alloc_nomem() };
        }
        let n = 0 as idx_t;
    }
    if usize::MAX < s as usize {
        if n != 0 {
            unsafe { return _gl_alloc_nomem() };
        }
        let s = 0 as idx_t;
    }
    unsafe { calloc(n as libc::c_ulong, s as libc::c_ulong) }
}