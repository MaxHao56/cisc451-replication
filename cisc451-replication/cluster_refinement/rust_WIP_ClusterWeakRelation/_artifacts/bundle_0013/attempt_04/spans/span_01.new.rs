pub unsafe extern "C" fn ximemdup(p: *const libc::c_void, s: idx_t) -> *mut libc::c_void {
    let ptr = ximalloc(s);
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
 