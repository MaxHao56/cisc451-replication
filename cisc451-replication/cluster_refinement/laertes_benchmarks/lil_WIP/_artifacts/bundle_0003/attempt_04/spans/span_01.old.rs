pub unsafe extern "C" fn lil_free_env(mut env: lil_env_t) {
    let mut i: size_t = 0;
    if env.is_null() { return }
    lil_free_value((*env).retval);
    hm_destroy(&mut (*env).varmap);
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*env).vars {
        free((**(*env).var.offset(i as isize)).n as *mut std::os::raw::c_void);
        lil_free_value((**(*env).var.offset(i as isize)).v);
        free((**(*env).var.offset(i as isize)).w as *mut std::os::raw::c_void);
        free(*(*env).var.offset(i as isize) as *mut std::os::raw::c_void);
        i = i.wrapping_add(1)
    }
    free((*env).var as *mut std::os::raw::c_void);
    free(env as *mut std::os::raw::c_void);
}