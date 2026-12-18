unsafe extern "C" fn fnc_catcher(mut lil: lil_t, mut argc: size_t,
                                 mut argv: *mut lil_value_t) -> lil_value_t {
    if argc == 0 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_alloc_string((*lil).catcher)
    } else {
        let mut catcher: *const std::os::raw::c_char =
            lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
        free((*lil).catcher as *mut std::os::raw::c_void);
        (*lil).catcher =
            if *catcher.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int != 0
               {
                strclone(catcher)
            } else { 0 as *mut std::os::raw::c_char }
    }
    return 0 as lil_value_t;
}