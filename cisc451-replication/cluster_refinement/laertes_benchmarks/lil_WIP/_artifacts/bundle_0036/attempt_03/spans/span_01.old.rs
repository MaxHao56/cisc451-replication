unsafe extern "C" fn fnc_dec(mut lil: lil_t, mut argc: size_t,
                             mut argv: *mut lil_value_t) -> lil_value_t {
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    return real_inc(lil,
                    lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
                    -if argc > 1 as std::os::raw::c_int as std::os::raw::c_ulong {
                         lil_to_double(*argv.offset(1 as std::os::raw::c_int as
                                                        isize))
                     } else { 1 as std::os::raw::c_int as std::os::raw::c_double } as
                        std::os::raw::c_float);
}