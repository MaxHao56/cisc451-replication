unsafe extern "C" fn fnc_split(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut sep: *const std::os::raw::c_char =
        b" \x00" as *const u8 as *const std::os::raw::c_char;
    let mut i: size_t = 0;
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut str: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc == 0 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc > 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        sep = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        if sep.is_null() || *sep.offset(0 as std::os::raw::c_int as isize) == 0 {
            return lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
        }
    }
    val = lil_alloc_string(b"\x00" as *const u8 as *const std::os::raw::c_char);
    str = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    list = lil_alloc_list();
    i = 0 as std::os::raw::c_int as size_t;
    while *str.offset(i as isize) != 0 {
        if !strchr(sep, *str.offset(i as isize) as std::os::raw::c_int).is_null() {
            lil_list_append(list, val);
            val =
                lil_alloc_string(b"\x00" as *const u8 as *const std::os::raw::c_char)
        } else { lil_append_char(val, *str.offset(i as isize)); }
        i = i.wrapping_add(1)
    }
    lil_list_append(list, val);
    val = lil_list_to_value(list, 1 as std::os::raw::c_int);
    lil_free_list(list);
    return val;
}