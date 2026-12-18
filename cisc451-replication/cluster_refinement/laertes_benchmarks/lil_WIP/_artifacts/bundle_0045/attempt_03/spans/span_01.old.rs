unsafe extern "C" fn fnc_index(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut index: size_t = 0;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    list = lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
    index = lil_to_integer(*argv.offset(1 as std::os::raw::c_int as isize)) as size_t;
    if index >= (*list).c {
        r = 0 as lil_value_t
    } else { r = lil_clone_value(*(*list).v.offset(index as isize)) }
    lil_free_list(list);
    return r;
}