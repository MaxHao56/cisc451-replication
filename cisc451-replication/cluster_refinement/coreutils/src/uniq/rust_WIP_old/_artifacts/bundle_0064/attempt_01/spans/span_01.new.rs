pub unsafe extern "C" fn xizalloc(s: idx_t) -> *mut libc::c_void {
    xicalloc(s, 1 as libc::c_int as idx_t)
}