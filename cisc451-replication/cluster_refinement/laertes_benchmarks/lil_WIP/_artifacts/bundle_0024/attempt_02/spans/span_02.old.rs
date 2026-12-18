unsafe extern "C" fn fnc_strpos(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut hay: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut str: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut min: size_t = 0 as std::os::raw::c_int as size_t;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        return lil_alloc_integer(-(1 as std::os::raw::c_int) as lilint_t)
    }
    hay = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    if argc > 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        min =
            atoll(lil_to_string(*argv.offset(2 as std::os::raw::c_int as isize))) as
                size_t;
        if min >= strlen(hay) {
            return lil_alloc_integer(-(1 as std::os::raw::c_int) as lilint_t)
        }
    }
    str =
        strstr(hay.offset(min as isize),
               lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize)));
    if str.is_null() {
        return lil_alloc_integer(-(1 as std::os::raw::c_int) as lilint_t)
    }
    return lil_alloc_integer(str.offset_from(hay) as std::os::raw::c_long as
                                 lilint_t);
}