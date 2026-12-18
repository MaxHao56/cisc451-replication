pub unsafe fn xmalloc(s: size_t) -> *mut libc::c_void {
    check_nonnull(malloc(s))
}