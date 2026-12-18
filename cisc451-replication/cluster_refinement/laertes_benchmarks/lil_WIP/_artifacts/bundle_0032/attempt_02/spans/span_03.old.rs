unsafe extern "C" fn fnc_rename(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut func: lil_func_t = 0 as *mut _lil_func_t;
    let mut oldname: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut newname: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    oldname = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    newname = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
    func = find_cmd(lil, oldname);
    if func.is_null() {
        let mut msg: *mut std::os::raw::c_char =
            malloc((24 as std::os::raw::c_int as
                        std::os::raw::c_ulong).wrapping_add(strlen(oldname))) as
                *mut std::os::raw::c_char;
        sprintf(msg,
                b"unknown function \'%s\'\x00" as *const u8 as
                    *const std::os::raw::c_char, oldname);
        lil_set_error_at(lil, (*lil).head, msg);
        free(msg as *mut std::os::raw::c_void);
        return 0 as lil_value_t
    }
    r = lil_alloc_string((*func).name);
    if *newname.offset(0 as std::os::raw::c_int as isize) != 0 {
        hm_put(&mut (*lil).cmdmap, oldname, 0 as *mut std::os::raw::c_void);
        hm_put(&mut (*lil).cmdmap, newname, func as *mut std::os::raw::c_void);
        free((*func).name as *mut std::os::raw::c_void);
        (*func).name = strclone(newname)
    } else { del_func(lil, func); }
    return r;
}