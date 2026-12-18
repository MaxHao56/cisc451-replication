unsafe extern "C" fn fnc_rand(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    return lil_alloc_double(rand() as std::os::raw::c_double /
                                0x7fffffff as std::os::raw::c_int as std::os::raw::c_double);
}