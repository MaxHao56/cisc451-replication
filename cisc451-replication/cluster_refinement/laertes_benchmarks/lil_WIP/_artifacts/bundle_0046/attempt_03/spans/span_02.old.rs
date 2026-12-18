unsafe extern "C" fn fnc_lmap(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut i: size_t = 0;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    list = lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
    i = 1 as std::os::raw::c_int as size_t;
    while i < argc {
        lil_set_var(lil, lil_to_string(*argv.offset(i as isize)),
                    lil_list_get(list,
                                 i.wrapping_sub(1 as std::os::raw::c_int as
                                                    std::os::raw::c_ulong)),
                    1 as std::os::raw::c_int);
        i = i.wrapping_add(1)
    }
    lil_free_list(list);
    return 0 as lil_value_t;
}