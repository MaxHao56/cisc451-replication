pub fn xzalloc(s: usize) -> *mut libc::c_void {
    xcalloc(s.try_into().unwrap(), 1)
}