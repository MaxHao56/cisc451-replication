unsafe extern "C" fn fnc_try(mut lil: lil_t, mut argc: size_t,
                             mut argv: *mut lil_value_t) -> lil_value_t {
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if (*lil).error != 0 { return 0 as lil_value_t }
    r =
        lil_parse_value(lil, *argv.offset(0 as std::os::raw::c_int as isize),
                        0 as std::os::raw::c_int);
    if (*lil).error != 0 {
        (*lil).error = 0 as std::os::raw::c_int;
        lil_free_value(r);
        if argc > 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            r =
                lil_parse_value(lil, *argv.offset(1 as std::os::raw::c_int as isize),
                                0 as std::os::raw::c_int)
        } else { r = 0 as lil_value_t }
    }
    return r;
}