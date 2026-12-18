pub unsafe extern "C" fn irealloc(
    p: *mut libc::c_void,
    s: idx_t,
) -> *mut libc::c_void {
    if s <= usize::MAX as idx_t {
        let new_size = if s == 0 { 1 } else { s as usize };
        realloc(p, new_size.try_into().unwrap())
    } else {
        _gl_alloc_nomem()
    }
}