pub unsafe extern "C" fn irealloc(
    mut p: *mut libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    if s as libc::c_ulong <= 18446744073709551615 as libc::c_ulong {
        p = realloc(p, (s | (s == 0) as libc::c_int as libc::c_long) as libc::c_ulong);
        return p;
    } else {
        return _gl_alloc_nomem()
    };
}