pub unsafe extern "C" fn xnmalloc(mut n: size_t, mut s: size_t) -> *mut libc::c_void {
    xreallocarray(ptr::null_mut(), n, s)
}