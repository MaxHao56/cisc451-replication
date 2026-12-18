unsafe extern "C" fn fnc_return(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    (*(*lil).env).breakrun = 1 as std::os::raw::c_int;
    lil_free_value((*(*lil).env).retval);
    (*(*lil).env).retval =
        if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            0 as lil_value_t
        } else { lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize)) };
    (*(*lil).env).retval_set = 1 as std::os::raw::c_int;
    return if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong {
               0 as lil_value_t
           } else {
               lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize))
           };
}