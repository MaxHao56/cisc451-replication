pub unsafe extern "C" fn lil_free_value(mut val: lil_value_t) {
    if val.is_null() { return }
    free((*val).d as *mut std::os::raw::c_void);
    free(val as *mut std::os::raw::c_void);
}