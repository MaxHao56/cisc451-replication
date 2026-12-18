unsafe extern "C" fn fnc_result(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    if argc > 0 as std::os::raw::c_int as std::os::raw::c_ulong {
        lil_free_value((*(*lil).env).retval);
        (*(*lil).env).retval =
            lil_clone_value(*argv.offset(0 as std::os::raw::c_int as isize));
        (*(*lil).env).retval_set = 1 as std::os::raw::c_int
    }
    return if (*(*lil).env).retval_set != 0 {
               lil_clone_value((*(*lil).env).retval)
           } else { 0 as lil_value_t };
}