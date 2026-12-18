unsafe extern "C" fn fnc_slice(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut slice: lil_list_t = 0 as *mut _lil_list_t;
    let mut i: size_t = 0;
    let mut from: lilint_t = 0;
    let mut to: lilint_t = 0;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
    }
    from = lil_to_integer(*argv.offset(1 as std::os::raw::c_int as isize));
    if from < 0 as std::os::raw::c_int as std::os::raw::c_longlong {
        from = 0 as std::os::raw::c_int as lilint_t
    }
    list = lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
    to =
        if argc > 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            lil_to_integer(*argv.offset(2 as std::os::raw::c_int as isize))
        } else { (*list).c as lilint_t };
    if to > (*list).c as lilint_t { to = (*list).c as lilint_t }
    if to < from { to = from }
    slice = lil_alloc_list();
    i = from as size_t;
    while i < to as size_t {
        lil_list_append(slice,
                        lil_clone_value(*(*list).v.offset(i as isize)));
        i = i.wrapping_add(1)
    }
    lil_free_list(list);
    r = lil_list_to_value(slice, 1 as std::os::raw::c_int);
    lil_free_list(slice);
    return r;
}