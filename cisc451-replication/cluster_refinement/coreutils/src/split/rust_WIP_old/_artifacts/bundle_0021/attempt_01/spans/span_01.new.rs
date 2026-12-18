pub unsafe extern "C" fn alignfree(ptr: *mut libc::c_void) {
    libc::free(ptr);
}