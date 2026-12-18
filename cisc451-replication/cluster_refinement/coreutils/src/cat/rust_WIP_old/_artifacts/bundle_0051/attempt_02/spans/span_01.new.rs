pub fn ximemdup(p: *const libc::c_void, s: idx_t) -> *mut libc::c_void {
    let ptr = unsafe { ximalloc(s) };
    if ptr.is_null() {
        return ptr;
    }
 