unsafe extern "C" fn fnc_local(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        let mut varname: *const std::os::raw::c_char =
            lil_to_string(*argv.offset(i as isize));
        if lil_find_local_var(lil, (*lil).env, varname).is_null() {
            lil_set_var(lil, varname, (*lil).empty, 2 as std::os::raw::c_int);
        }
        i = i.wrapping_add(1)
    }
    return 0 as lil_value_t;
}