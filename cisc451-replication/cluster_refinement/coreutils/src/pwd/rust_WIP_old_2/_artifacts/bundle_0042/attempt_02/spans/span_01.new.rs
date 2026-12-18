pub fn xnmalloc(n: usize, s: usize) -> *mut libc::c_void {
    unsafe { xreallocarray(ptr::null_mut(), n as size_t, s as size_t) }
}