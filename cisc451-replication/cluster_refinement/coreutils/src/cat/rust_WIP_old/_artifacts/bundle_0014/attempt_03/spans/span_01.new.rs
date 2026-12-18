pub fn imalloc(s: idx_t) -> *mut libc::c_void {
    if s <= usize::MAX as idx_t {
        unsafe { malloc((s as usize).try_into().unwrap()) }
    } else {
        unsafe { _gl_alloc_nomem() }
    }
}