pub unsafe extern "C" fn irealloc(
    p: *mut libc::c_void,
    s: idx_t,
) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        let size = if s == 0 { 1 } else { s as libc::c_long } as u64;
        let p = realloc(p, size);
        return p;
    } else {
        return _gl_alloc_nomem();
 