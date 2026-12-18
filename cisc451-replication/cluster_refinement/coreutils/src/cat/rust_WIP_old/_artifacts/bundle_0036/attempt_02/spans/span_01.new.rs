pub fn xizalloc(s: idx_t) -> *mut libc::c_void {
    unsafe { xicalloc(s, 1) }
}