pub fn xirealloc(p: *mut libc::c_void, s: idx_t) -> *mut libc::c_void {
    unsafe { check_nonnull(irealloc(p, s)) }
}
#[no_mangle]
pub unsafe extern "C" fn xreallocarray(
 