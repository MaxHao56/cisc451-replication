pub unsafe extern "C" fn xirealloc(
    p: *mut libc::c_void,
    s: idx_t,
) -> *mut libc::c_void {
    check_nonnull(irealloc(p, s))
}