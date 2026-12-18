pub unsafe extern "C" fn xmemdup(p: *const libc::c_void, s: size_t) -> *mut libc::c_void {
    memcpy(xmalloc(s), p, s)
}
#[no_mangle]
pub unsafe extern "C" fn ximemdup(
 