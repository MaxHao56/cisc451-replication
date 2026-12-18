pub unsafe extern "C" fn xcalloc(n: size_t, s: size_t) -> *mut libc::c_void {
    check_nonnull(calloc(n, s))
}