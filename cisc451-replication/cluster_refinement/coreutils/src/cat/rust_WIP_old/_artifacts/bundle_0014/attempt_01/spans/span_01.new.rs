pub fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s <= usize::MAX as idx_t {
        unsafe { malloc(s as usize) }
    } else {
        _gl_alloc_nomem()
    }
}