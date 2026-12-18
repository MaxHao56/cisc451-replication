pub fn xzalloc(s: usize) -> *mut libc::c_void {
    xcalloc(s, 1)
}