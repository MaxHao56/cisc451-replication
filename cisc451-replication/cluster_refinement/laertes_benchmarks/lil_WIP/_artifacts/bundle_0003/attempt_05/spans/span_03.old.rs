unsafe extern "C" fn fnc_enveval(mut lil: lil_t, mut argc: size_t,
                                 mut argv: *mut lil_value_t) -> lil_value_t {
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut invars: lil_list_t = 0 as lil_list_t;
    let mut outvars: lil_list_t = 0 as lil_list_t;
    let mut varvalues: *mut lil_value_t = 0 as *mut lil_value_t;
    let mut codeindex: std::os::raw::c_int = 0;
    let mut i: size_t = 0;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        codeindex = 0 as std::os::raw::c_int
    } else if argc >= 2 as std::os::raw::c_int as std::os::raw::c_ulong {
        invars =
            lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
        varvalues =
            malloc((::std::mem::size_of::<lil_value_t>() as
                        std::os::raw::c_ulong).wrapping_mul(lil_list_size(invars))) as
                *mut lil_value_t;
        i = 0 as std::os::raw::c_int as size_t;
        while i < lil_list_size(invars) {
            let ref mut fresh32 = *varvalues.offset(i as isize);
            *fresh32 =
                lil_clone_value(lil_get_var(lil,
                                            lil_to_string(lil_list_get(invars,
                                                                       i))));
            i = i.wrapping_add(1)
        }
        if argc > 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            codeindex = 2 as std::os::raw::c_int;
            outvars =
                lil_subst_to_list(lil,
                                  *argv.offset(1 as std::os::raw::c_int as isize))
        } else { codeindex = 1 as std::os::raw::c_int }
    }
    lil_push_env(lil);
    if !invars.is_null() {
        i = 0 as std::os::raw::c_int as size_t;
        while i < lil_list_size(invars) {
            lil_set_var(lil, lil_to_string(lil_list_get(invars, i)),
                        *varvalues.offset(i as isize), 2 as std::os::raw::c_int);
            lil_free_value(*varvalues.offset(i as isize));
            i = i.wrapping_add(1)
        }
    }
    r =
        lil_parse_value(lil, *argv.offset(codeindex as isize),
                        0 as std::os::raw::c_int);
    if !invars.is_null() || !outvars.is_null() {
        if !outvars.is_null() {
            varvalues =
                realloc(varvalues as *mut std::os::raw::c_void,
                        (::std::mem::size_of::<lil_value_t>() as
                             std::os::raw::c_ulong).wrapping_mul(lil_list_size(outvars)))
                    as *mut lil_value_t;
            i = 0 as std::os::raw::c_int as size_t;
            while i < lil_list_size(outvars) {
                let ref mut fresh33 = *varvalues.offset(i as isize);
                *fresh33 =
                    lil_clone_value(lil_get_var(lil,
                                                lil_to_string(lil_list_get(outvars,
                                                                           i))));
                i = i.wrapping_add(1)
            }
        } else {
            i = 0 as std::os::raw::c_int as size_t;
            while i < lil_list_size(invars) {
                let ref mut fresh34 = *varvalues.offset(i as isize);
                *fresh34 =
                    lil_clone_value(lil_get_var(lil,
                                                lil_to_string(lil_list_get(invars,
                                                                           i))));
                i = i.wrapping_add(1)
            }
        }
    }
    lil_pop_env(lil);
    if !invars.is_null() {
        if !outvars.is_null() {
            i = 0 as std::os::raw::c_int as size_t;
            while i < lil_list_size(outvars) {
                lil_set_var(lil, lil_to_string(lil_list_get(outvars, i)),
                            *varvalues.offset(i as isize), 1 as std::os::raw::c_int);
                lil_free_value(*varvalues.offset(i as isize));
                i = i.wrapping_add(1)
            }
        } else {
            i = 0 as std::os::raw::c_int as size_t;
            while i < lil_list_size(invars) {
                lil_set_var(lil, lil_to_string(lil_list_get(invars, i)),
                            *varvalues.offset(i as isize), 1 as std::os::raw::c_int);
                lil_free_value(*varvalues.offset(i as isize));
                i = i.wrapping_add(1)
            }
        }
        lil_free_list(invars);
        if !outvars.is_null() { lil_free_list(outvars); }
        free(varvalues as *mut std::os::raw::c_void);
    }
    return r;
}