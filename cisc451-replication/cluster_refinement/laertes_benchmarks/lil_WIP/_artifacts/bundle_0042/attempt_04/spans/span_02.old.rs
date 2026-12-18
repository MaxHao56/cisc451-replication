unsafe extern "C" fn fnc_list(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = lil_alloc_list();
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        lil_list_append(list, lil_clone_value(*argv.offset(i as isize)));
        i = i.wrapping_add(1)
    }
    r = lil_list_to_value(list, 1 as std::os::raw::c_int);
    lil_free_list(list);
    return r;
}