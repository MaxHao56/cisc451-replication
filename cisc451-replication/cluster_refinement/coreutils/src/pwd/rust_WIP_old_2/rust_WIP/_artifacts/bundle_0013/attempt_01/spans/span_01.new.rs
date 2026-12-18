pub unsafe extern "C" fn irealloc(
    mut p: *mut libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    if s as libc::c_ulong <= 18446744073709551615 {
        let size = if s == 0 { 1 } else { s };
        p = realloc(p, size as libc::c_ulong);
        return p;
    } else {
        return _gl_alloc_nomem();
 