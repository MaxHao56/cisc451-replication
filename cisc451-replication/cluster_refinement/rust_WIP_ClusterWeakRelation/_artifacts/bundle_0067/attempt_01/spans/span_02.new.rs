pub fn xmemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    unsafe {
        let new_ptr = xmalloc(s);
        memcpy(new_ptr, p, s);
        new_ptr
 