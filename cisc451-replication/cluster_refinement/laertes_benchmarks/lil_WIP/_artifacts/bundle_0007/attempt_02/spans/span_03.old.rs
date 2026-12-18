unsafe extern "C" fn fnc_func(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    let mut name: lil_value_t = 0 as *mut _lil_value_t;
    let mut cmd: lil_func_t = 0 as *mut _lil_func_t;
    let mut fargs: lil_list_t = 0 as *mut _lil_list_t;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc >= 3 as std::os::raw::c_int as std::os::raw::c_ulong {
        name = lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize));
        fargs =
            lil_subst_to_list(lil, *argv.offset(1 as std::os::raw::c_int as isize));
        cmd =
            add_func(lil,
                     lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)));
        (*cmd).argnames = fargs;
        (*cmd).code = lil_clone_value(*argv.offset(2 as std::os::raw::c_int as isize))
    } else {
        name =
            lil_unused_name(lil,
                            b"anonymous-function\x00" as *const u8 as
                                *const std::os::raw::c_char);
        if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            let mut tmp: lil_value_t =
                lil_alloc_string(b"args\x00" as *const u8 as
                                     *const std::os::raw::c_char);
            fargs = lil_subst_to_list(lil, tmp);
            lil_free_value(tmp);
            cmd = add_func(lil, lil_to_string(name));
            (*cmd).argnames = fargs;
            (*cmd).code =
                lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
        } else {
            fargs =
                lil_subst_to_list(lil,
                                  *argv.offset(0 as std::os::raw::c_int as isize));
            cmd = add_func(lil, lil_to_string(name));
            (*cmd).argnames = fargs;
            (*cmd).code =
                lil_clone_value(*argv.offset(1 as std::os::raw::c_int as isize))
        }
    }
    return name;
}