pub fn xnmalloc(n: usize, s: usize) -> *mut libc::c_void {
    unsafe { xreallocarray(std::ptr::null_mut(), n as u64, s as u64) }
}