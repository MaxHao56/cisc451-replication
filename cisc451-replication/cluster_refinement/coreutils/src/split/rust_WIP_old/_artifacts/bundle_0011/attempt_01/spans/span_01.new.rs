pub unsafe extern "C" fn xirealloc(mut p: *mut libc::c_void, mut s: idx_t) -> *mut libc::c_void {
    check_nonnull(irealloc(p, s))
}
#[no_mangle]
pub unsafe extern "C" fn xreallocarray(
 