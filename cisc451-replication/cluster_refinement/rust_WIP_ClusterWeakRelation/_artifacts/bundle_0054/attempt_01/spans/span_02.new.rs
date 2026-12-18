pub unsafe fn x2realloc(p: *mut libc::c_void, ps: *mut size_t) -> *mut libc::c_void {
    x2nrealloc(p, ps, 1)
}
#[no_mangle]
pub unsafe extern "C" fn x2nrealloc(
 