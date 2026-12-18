pub unsafe extern "C" fn ti_buffer_free(mut buffer: *mut ti_buffer) {
    free(buffer as *mut std::os::raw::c_void);
}