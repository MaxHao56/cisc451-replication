pub unsafe extern "C" fn alignfree(mut ptr: *mut libc::c_void) {
    free(ptr);
}