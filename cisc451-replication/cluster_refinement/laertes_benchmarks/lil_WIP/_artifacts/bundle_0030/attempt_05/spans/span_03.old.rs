unsafe extern "C" fn add_func(mut lil: lil_t, mut name: *const std::os::raw::c_char)
 -> lil_func_t {
    let mut cmd: lil_func_t = 0 as *mut _lil_func_t;
    let mut ncmd: *mut lil_func_t = 0 as *mut lil_func_t;
    cmd = find_cmd(lil, name);
    if !cmd.is_null() {
        if !(*cmd).argnames.is_null() { lil_free_list((*cmd).argnames); }
        lil_free_value((*cmd).code);
        (*cmd).argnames = 0 as lil_list_t;
        (*cmd).code = 0 as lil_value_t;
        (*cmd).proc_0 = None;
        return cmd
    }
    cmd =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_func_t>() as std::os::raw::c_ulong) as
            lil_func_t;
    (*cmd).name = strclone(name);
    ncmd =
        realloc((*lil).cmd as *mut std::os::raw::c_void,
                (::std::mem::size_of::<lil_func_t>() as
                     std::os::raw::c_ulong).wrapping_mul((*lil).cmds.wrapping_add(1 as
                                                                              std::os::raw::c_int
                                                                              as
                                                                              std::os::raw::c_ulong)))
            as *mut lil_func_t;
    if ncmd.is_null() {
        free(cmd as *mut std::os::raw::c_void);
        return 0 as lil_func_t
    }
    (*lil).cmd = ncmd;
    let fresh7 = (*lil).cmds;
    (*lil).cmds = (*lil).cmds.wrapping_add(1);
    let ref mut fresh8 = *ncmd.offset(fresh7 as isize);
    *fresh8 = cmd;
    hm_put(&mut (*lil).cmdmap, name, cmd as *mut std::os::raw::c_void);
    return cmd;
}