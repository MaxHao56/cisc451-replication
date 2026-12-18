unsafe extern "C" fn fnc_append(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    let mut base: size_t = 1 as std::os::raw::c_int as size_t;
    let mut access: std::os::raw::c_int = 1 as std::os::raw::c_int;
    let mut varname: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    varname = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    if strcmp(varname, b"global\x00" as *const u8 as *const std::os::raw::c_char) == 0
       {
        if argc < 3 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        varname = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        base = 2 as std::os::raw::c_int as size_t;
        access = 0 as std::os::raw::c_int
    }
    list = lil_subst_to_list(lil, lil_get_var(lil, varname));
    i = base;
    while i < argc {
        lil_list_append(list, lil_clone_value(*argv.offset(i as isize)));
        i = i.wrapping_add(1)
    }
    r = lil_list_to_value(list, 1 as std::os::raw::c_int);
    lil_free_list(list);
    lil_set_var(lil, varname, r, access);
    return r;
}