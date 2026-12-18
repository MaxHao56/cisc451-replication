pub fn xnmalloc(n: usize, s: usize) -> *mut libc::c_void {
    xreallocarray(ptr::null_mut(), n, s)
}