pub fn xnmalloc(n: usize, s: usize) -> *mut libc::c_void {
    unsafe { xreallocarray(core::ptr::null_mut(), n as u64, s as u64) }
}