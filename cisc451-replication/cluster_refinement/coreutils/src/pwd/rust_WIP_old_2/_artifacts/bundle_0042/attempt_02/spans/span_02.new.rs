pub fn xmemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    unsafe {
        let new_ptr = xmalloc(s as size_t);
        memcpy(new_ptr, p, s as size_t);
        new_ptr
 