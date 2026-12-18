unsafe extern "C" fn default_bzfree(mut opaque: *mut std::os::raw::c_void,
                                    mut addr: *mut std::os::raw::c_void) {
    if !addr.is_null() { free(addr); };
}