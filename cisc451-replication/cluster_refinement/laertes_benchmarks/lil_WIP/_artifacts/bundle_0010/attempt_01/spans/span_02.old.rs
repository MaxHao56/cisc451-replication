unsafe extern "C" fn fnc_watch(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0;
    let mut wcode: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    wcode =
        lil_to_string(*argv.offset(argc.wrapping_sub(1 as std::os::raw::c_int as
                                                         std::os::raw::c_ulong) as
                                       isize));
    i = 0 as std::os::raw::c_int as size_t;
    while i.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong) < argc {
        let mut vname: *const std::os::raw::c_char =
            lil_to_string(*argv.offset(i as isize));
        let mut v: lil_var_t = 0 as *mut _lil_var_t;
        if !(*vname.offset(0 as std::os::raw::c_int as isize) == 0) {
            v =
                lil_find_var(lil, (*lil).env,
                             lil_to_string(*argv.offset(i as isize)));
            if v.is_null() {
                v =
                    lil_set_var(lil, vname, 0 as lil_value_t,
                                2 as std::os::raw::c_int)
            }
            free((*v).w as *mut std::os::raw::c_void);
            (*v).w =
                if *wcode.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int !=
                       0 {
                    strclone(wcode)
                } else { 0 as *mut std::os::raw::c_char }
        }
        i = i.wrapping_add(1)
    }
    return 0 as lil_value_t;
}