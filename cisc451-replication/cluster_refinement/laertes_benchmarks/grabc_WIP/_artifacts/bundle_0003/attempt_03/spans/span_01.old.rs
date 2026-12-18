unsafe extern "C" fn run_static_initializers() {
    cross_cursor = 0 as *const std::os::raw::c_void as *mut std::os::raw::c_void as Cursor
}