unsafe extern "C" fn fnc_eval(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_parse_value(lil, *argv.offset(0 as std::os::raw::c_int as isize),
                               0 as std::os::raw::c_int)
    }
    if argc > 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        let mut val: lil_value_t = alloc_value(0 as *const std::os::raw::c_char);
        let mut r: lil_value_t = 0 as *mut _lil_value_t;
        let mut i: size_t = 0;
        i = 0 as std::os::raw::c_int as size_t;
        while i < argc {
            if i != 0 { lil_append_char(val, ' ' as i32 as std::os::raw::c_char); }
            lil_append_val(val, *argv.offset(i as isize));
            i = i.wrapping_add(1)
        }
        r = lil_parse_value(lil, val, 0 as std::os::raw::c_int);
        lil_free_value(val);
        return r
    }
    return 0 as lil_value_t;
}