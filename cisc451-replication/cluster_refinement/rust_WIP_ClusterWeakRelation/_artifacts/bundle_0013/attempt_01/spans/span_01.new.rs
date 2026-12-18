pub unsafe extern "C" fn ximemdup(p: *const libc::c_void, s: idx_t) -> *mut libc::c_void {
    let new_ptr = ximalloc(s);
    if new_ptr.is_null() {
        return std::ptr::null_mut();
    }
 