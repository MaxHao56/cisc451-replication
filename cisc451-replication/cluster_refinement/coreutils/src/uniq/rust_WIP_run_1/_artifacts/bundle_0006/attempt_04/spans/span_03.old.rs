pub unsafe extern "C" fn ximalloc(mut s: idx_t) -> *mut libc::c_void {
    return check_nonnull(imalloc(s));
}