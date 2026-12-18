unsafe extern "C" fn fnc_length(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0;
    let mut total: size_t = 0 as std::os::raw::c_int as size_t;
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        if i != 0 { total = total.wrapping_add(1) }
        total =
            (total as
                 std::os::raw::c_ulong).wrapping_add(strlen(lil_to_string(*argv.offset(i
                                                                                   as
                                                                                   isize))))
                as size_t as size_t;
        i = i.wrapping_add(1)
    }
    return lil_alloc_integer(total as lilint_t);
}