pub unsafe extern "C" fn xicalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    check_nonnull(icalloc(n, s))
}