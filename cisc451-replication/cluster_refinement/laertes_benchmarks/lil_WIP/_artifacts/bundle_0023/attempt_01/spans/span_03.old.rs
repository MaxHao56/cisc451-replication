pub unsafe extern "C" fn lil_set_data(mut lil: lil_t,
                                      mut data: *mut std::os::raw::c_void) {
    (*lil).data = data;
}