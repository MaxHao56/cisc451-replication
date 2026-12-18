unsafe extern "C" fn fnc_foreach(mut lil: lil_t, mut argc: size_t,
                                 mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut rlist: lil_list_t = 0 as *mut _lil_list_t;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    let mut listidx: size_t = 0 as std::os::raw::c_int as size_t;
    let mut codeidx: size_t = 1 as std::os::raw::c_int as size_t;
    let mut varname: *const std::os::raw::c_char =
        b"i\x00" as *const u8 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc >= 3 as std::os::raw::c_int as std::os::raw::c_ulong {
        varname = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
        listidx = 1 as std::os::raw::c_int as size_t;
        codeidx = 2 as std::os::raw::c_int as size_t
    }
    rlist = lil_alloc_list();
    list = lil_subst_to_list(lil, *argv.offset(listidx as isize));
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*list).c {
        let mut rv: lil_value_t = 0 as *mut _lil_value_t;
        lil_set_var(lil, varname, *(*list).v.offset(i as isize),
                    3 as std::os::raw::c_int);
        rv =
            lil_parse_value(lil, *argv.offset(codeidx as isize),
                            0 as std::os::raw::c_int);
        if (*rv).l != 0 {
            lil_list_append(rlist, rv);
        } else { lil_free_value(rv); }
        if (*(*lil).env).breakrun != 0 || (*lil).error != 0 { break ; }
        i = i.wrapping_add(1)
    }
    r = lil_list_to_value(rlist, 1 as std::os::raw::c_int);
    lil_free_list(list);
    lil_free_list(rlist);
    return r;
}