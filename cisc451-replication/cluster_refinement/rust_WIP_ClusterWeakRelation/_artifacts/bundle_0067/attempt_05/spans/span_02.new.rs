pub fn xmemdup(p: *const libc::c_void, s: usize) -> *mut libc::c_void {
    unsafe {
        let new_ptr = xmalloc(s as u64);
        core::ptr::copy_nonoverlapping(p as *const u8, new_ptr as *mut u8, s);
        new_ptr
 