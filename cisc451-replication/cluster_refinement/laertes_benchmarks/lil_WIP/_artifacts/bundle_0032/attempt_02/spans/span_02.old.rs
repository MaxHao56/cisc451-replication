unsafe extern "C" fn del_func(mut lil: lil_t, mut cmd: lil_func_t) {
    let mut i: size_t = 0;
    let mut index: size_t = (*lil).cmds;
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*lil).cmds {
        if *(*lil).cmd.offset(i as isize) == cmd {
            index = i;
            break ;
        } else { i = i.wrapping_add(1) }
    }
    if index == (*lil).cmds { return }
    hm_put(&mut (*lil).cmdmap, (*cmd).name, 0 as *mut std::os::raw::c_void);
    if !(*cmd).argnames.is_null() { lil_free_list((*cmd).argnames); }
    lil_free_value((*cmd).code);
    free((*cmd).name as *mut std::os::raw::c_void);
    free(cmd as *mut std::os::raw::c_void);
    (*lil).cmds = (*lil).cmds.wrapping_sub(1);
    i = index;
    while i < (*lil).cmds {
        let ref mut fresh9 = *(*lil).cmd.offset(i as isize);
        *fresh9 =
            *(*lil).cmd.offset(i.wrapping_add(1 as std::os::raw::c_int as
                                                  std::os::raw::c_ulong) as isize);
        i = i.wrapping_add(1)
    };
}