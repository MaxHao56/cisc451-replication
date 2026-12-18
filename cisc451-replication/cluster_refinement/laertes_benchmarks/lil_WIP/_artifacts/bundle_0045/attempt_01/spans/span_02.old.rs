unsafe extern "C" fn fnc_indexof(mut lil: lil_t, mut argc: size_t,
                                 mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut index: size_t = 0;
    let mut r: lil_value_t = 0 as lil_value_t;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    list = lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
    index = 0 as std::os::raw::c_int as size_t;
    while index < (*list).c {
        if strcmp(lil_to_string(*(*list).v.offset(index as isize)),
                  lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize))) == 0
           {
            r = lil_alloc_integer(index as lilint_t);
            break ;
        } else { index = index.wrapping_add(1) }
    }
    lil_free_list(list);
    return r;
}