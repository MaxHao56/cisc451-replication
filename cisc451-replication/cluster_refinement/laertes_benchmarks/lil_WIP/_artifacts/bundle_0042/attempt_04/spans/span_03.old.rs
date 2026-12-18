unsafe extern "C" fn fnc_filter(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut filtered: lil_list_t = 0 as *mut _lil_list_t;
    let mut i: size_t = 0;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut varname: *const std::os::raw::c_char =
        b"x\x00" as *const u8 as *const std::os::raw::c_char;
    let mut base: std::os::raw::c_int = 0 as std::os::raw::c_int;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
    }
    if argc > 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        base = 1 as std::os::raw::c_int;
        varname = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize))
    }
    list = lil_subst_to_list(lil, *argv.offset(base as isize));
    filtered = lil_alloc_list();
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*list).c && (*(*lil).env).breakrun == 0 {
        lil_set_var(lil, varname, *(*list).v.offset(i as isize),
                    3 as std::os::raw::c_int);
        r =
            lil_eval_expr(lil,
                          *argv.offset((base + 1 as std::os::raw::c_int) as isize));
        if lil_to_boolean(r) != 0 {
            lil_list_append(filtered,
                            lil_clone_value(*(*list).v.offset(i as isize)));
        }
        lil_free_value(r);
        i = i.wrapping_add(1)
    }
    lil_free_list(list);
    r = lil_list_to_value(filtered, 1 as std::os::raw::c_int);
    lil_free_list(filtered);
    return r;
}