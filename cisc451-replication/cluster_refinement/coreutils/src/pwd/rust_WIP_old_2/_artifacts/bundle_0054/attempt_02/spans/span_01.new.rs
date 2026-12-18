pub unsafe extern "C" fn xmalloc(mut s: size_t) -> *mut libc::c_void {
    check_nonnull(malloc(s))
}