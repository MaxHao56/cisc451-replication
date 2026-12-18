pub fn xmemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    unsafe {
        let new_ptr = xmalloc(s.try_into().unwrap());
        memcpy(new_ptr, p, s.try_into().unwrap());
        new_ptr
 