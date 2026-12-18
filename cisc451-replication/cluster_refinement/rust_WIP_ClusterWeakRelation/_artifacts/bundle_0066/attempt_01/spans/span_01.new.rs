pub unsafe extern "C" fn ximalloc(s: idx_t) -> *mut libc::c_void {
    check_nonnull(imalloc(s))
}