unsafe extern "C" fn fnc_set(mut lil: lil_t, mut argc: size_t,
                             mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0 as std::os::raw::c_int as size_t;
    let mut var: lil_var_t = 0 as lil_var_t;
    let mut access: std::os::raw::c_int = 1 as std::os::raw::c_int;
    if argc == 0 { return 0 as lil_value_t }
    if strcmp(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
              b"global\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        i = 1 as std::os::raw::c_int as size_t;
        access = 0 as std::os::raw::c_int
    }
    while i < argc {
        if argc == i.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong) {
            return lil_clone_value(lil_get_var(lil,
                                               lil_to_string(*argv.offset(i as
                                                                              isize))))
        }
        var =
            lil_set_var(lil, lil_to_string(*argv.offset(i as isize)),
                        *argv.offset(i.wrapping_add(1 as std::os::raw::c_int as
                                                        std::os::raw::c_ulong) as
                                         isize), access);
        i =
            (i as
                 std::os::raw::c_ulong).wrapping_add(2 as std::os::raw::c_int as
                                                 std::os::raw::c_ulong) as size_t as
                size_t
    }
    return if !var.is_null() {
               lil_clone_value((*var).v)
           } else { 0 as lil_value_t };
}