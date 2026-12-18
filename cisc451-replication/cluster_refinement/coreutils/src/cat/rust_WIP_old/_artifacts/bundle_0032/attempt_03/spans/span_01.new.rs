pub fn xzalloc(s: usize) -> *mut libc::c_void {
    unsafe { xcalloc(s.try_into().unwrap(), 1) }
}