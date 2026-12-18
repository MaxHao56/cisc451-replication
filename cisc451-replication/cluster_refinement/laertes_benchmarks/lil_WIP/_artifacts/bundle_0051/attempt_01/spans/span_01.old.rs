unsafe extern "C" fn fnc_concat(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut tmp: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    r = lil_alloc_string(b"\x00" as *const u8 as *const std::os::raw::c_char);
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        list = lil_subst_to_list(lil, *argv.offset(i as isize));
        tmp = lil_list_to_value(list, 1 as std::os::raw::c_int);
        lil_free_list(list);
        lil_append_val(r, tmp);
        lil_free_value(tmp);
        i = i.wrapping_add(1)
    }
    return r;
}