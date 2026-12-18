pub unsafe extern "C" fn lil_get_data(mut lil: lil_t) -> *mut std::os::raw::c_void {
    return (*lil).data;
}