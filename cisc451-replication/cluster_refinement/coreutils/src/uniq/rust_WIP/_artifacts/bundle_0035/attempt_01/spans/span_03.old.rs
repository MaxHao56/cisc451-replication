pub unsafe extern "C" fn xizalloc(mut s: idx_t) -> *mut libc::c_void {
    return xicalloc(s, 1 as libc::c_int as idx_t);
}