pub unsafe extern "C" fn lil_free(mut lil: lil_t) {
    let mut i: size_t = 0;
    if lil.is_null() { return }
    free((*lil).err_msg as *mut std::os::raw::c_void);
    lil_free_value((*lil).empty);
    while !(*lil).env.is_null() {
        let mut next: lil_env_t = (*(*lil).env).parent;
        lil_free_env((*lil).env);
        (*lil).env = next
    }
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*lil).cmds {
        if !(**(*lil).cmd.offset(i as isize)).argnames.is_null() {
            lil_free_list((**(*lil).cmd.offset(i as isize)).argnames);
        }
        lil_free_value((**(*lil).cmd.offset(i as isize)).code);
        free((**(*lil).cmd.offset(i as isize)).name as *mut std::os::raw::c_void);
        free(*(*lil).cmd.offset(i as isize) as *mut std::os::raw::c_void);
        i = i.wrapping_add(1)
    }
    hm_destroy(&mut (*lil).cmdmap);
    free((*lil).cmd as *mut std::os::raw::c_void);
    free((*lil).dollarprefix as *mut std::os::raw::c_void);
    free((*lil).catcher as *mut std::os::raw::c_void);
    free(lil as *mut std::os::raw::c_void);
}