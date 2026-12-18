unsafe extern "C" fn fnc_for(mut lil: lil_t, mut argc: size_t,
                             mut argv: *mut lil_value_t) -> lil_value_t {
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut r: lil_value_t = 0 as lil_value_t;
    if argc < 4 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    lil_free_value(lil_parse_value(lil,
                                   *argv.offset(0 as std::os::raw::c_int as isize),
                                   0 as std::os::raw::c_int));
    while (*lil).error == 0 && (*(*lil).env).breakrun == 0 {
        val = lil_eval_expr(lil, *argv.offset(1 as std::os::raw::c_int as isize));
        if val.is_null() || (*lil).error != 0 { return 0 as lil_value_t }
        if lil_to_boolean(val) == 0 {
            lil_free_value(val);
            break ;
        } else {
            if !r.is_null() { lil_free_value(r); }
            r =
                lil_parse_value(lil, *argv.offset(3 as std::os::raw::c_int as isize),
                                0 as std::os::raw::c_int);
            lil_free_value(val);
            lil_free_value(lil_parse_value(lil,
                                           *argv.offset(2 as std::os::raw::c_int as
                                                            isize),
                                           0 as std::os::raw::c_int));
        }
    }
    return r;
}