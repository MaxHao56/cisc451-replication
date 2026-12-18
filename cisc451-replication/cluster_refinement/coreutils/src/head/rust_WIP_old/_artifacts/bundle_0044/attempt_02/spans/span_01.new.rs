pub fn xinmalloc(n: idx_t, s: idx_t) -> *mut libc::c_void {
    unsafe { xireallocarray(std::ptr::null_mut(), n, s) }
}