pub unsafe extern "C" fn lil_freemem(mut ptr: *mut std::os::raw::c_void) {
    free(ptr);
}