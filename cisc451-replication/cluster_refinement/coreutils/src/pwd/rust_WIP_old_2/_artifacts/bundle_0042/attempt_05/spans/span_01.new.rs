pub fn xnmalloc(n: usize, s: usize) -> *mut libc::c_void {
    unsafe { xreallocarray(std::ptr::null_mut(), n.try_into().unwrap(), s.try_into().unwrap()) }
}