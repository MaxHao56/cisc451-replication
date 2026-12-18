pub fn x2realloc(mut p: *mut libc::c_void, mut ps: *mut size_t) -> *mut libc::c_void {
    unsafe { x2nrealloc(p, ps, 1) }
}
#[no_mangle]
pub unsafe extern "C" fn x2nrealloc(
 