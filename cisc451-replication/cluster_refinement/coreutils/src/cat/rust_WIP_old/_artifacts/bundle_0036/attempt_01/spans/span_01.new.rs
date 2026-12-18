pub fn xizalloc(s: idx_t) -> *mut libc::c_void {
    xicalloc(s, 1)
}