unsafe extern "C" fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s as u64 <= u64::MAX {
        malloc(s as u64)
    } else {
        _gl_alloc_nomem()
    }
}