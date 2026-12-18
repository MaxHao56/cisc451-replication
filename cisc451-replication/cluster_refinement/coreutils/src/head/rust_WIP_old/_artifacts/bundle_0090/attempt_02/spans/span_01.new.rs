pub fn ximalloc(s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(imalloc(s)) }
}