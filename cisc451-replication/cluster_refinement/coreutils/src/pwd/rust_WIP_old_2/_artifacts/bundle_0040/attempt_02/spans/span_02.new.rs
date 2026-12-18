unsafe extern "C" fn irealloc(
    mut p: *mut libc::c_void,
    mut s: idx_t,
) -> *mut libc::c_void {
    if (s as u64) <= u64::MAX {
        p = realloc(p, ((s | ((s == 0) as i32) as idx_t) as usize).try_into().unwrap());
        return p;
    } else {
        return _gl_alloc_nomem()
    };
}