unsafe extern "C" fn fnc_system(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut sargv: *mut *const std::os::raw::c_char =
        malloc((::std::mem::size_of::<*mut std::os::raw::c_char>() as
                    std::os::raw::c_ulong).wrapping_mul(argc.wrapping_add(1 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      std::os::raw::c_ulong)))
            as *mut *const std::os::raw::c_char;
    let mut r: lil_value_t = 0 as lil_value_t;
    let mut rv: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut i: size_t = 0;
    if argc == 0 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        let ref mut fresh1 = *sargv.offset(i as isize);
        *fresh1 = lil_to_string(*argv.offset(i as isize));
        i = i.wrapping_add(1)
    }
    let ref mut fresh2 = *sargv.offset(argc as isize);
    *fresh2 = 0 as *const std::os::raw::c_char;
    rv = do_system(argc, sargv as *mut *mut std::os::raw::c_char);
    if !rv.is_null() {
        r = lil_alloc_string(rv);
        free(rv as *mut std::os::raw::c_void);
    }
    free(sargv as *mut std::os::raw::c_void);
    return r;
}