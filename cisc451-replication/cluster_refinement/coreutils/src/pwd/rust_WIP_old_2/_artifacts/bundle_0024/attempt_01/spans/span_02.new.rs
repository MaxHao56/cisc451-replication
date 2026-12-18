pub unsafe extern "C" fn xizalloc(mut s: idx_t) -> *mut libc::c_void {
    xicalloc(s, 1)
}