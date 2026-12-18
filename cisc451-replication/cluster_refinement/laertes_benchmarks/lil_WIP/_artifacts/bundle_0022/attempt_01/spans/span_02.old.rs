unsafe extern "C" fn fnc_streq(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    return lil_alloc_integer(if strcmp(lil_to_string(*argv.offset(0 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      isize)),
                                       lil_to_string(*argv.offset(1 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      isize)))
                                    != 0 {
                                 0 as std::os::raw::c_int
                             } else { 1 as std::os::raw::c_int } as lilint_t);
}