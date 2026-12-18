pub unsafe extern "C" fn lil_get_var_or(mut lil: lil_t,
                                        mut name: *const std::os::raw::c_char,
                                        mut defvalue: lil_value_t)
 -> lil_value_t {
    let mut var: lil_var_t = lil_find_var(lil, (*lil).env, name);
    let mut retval: lil_value_t =
        if !var.is_null() { (*var).v } else { defvalue };
    if (*lil).callback[7 as std::os::raw::c_int as usize].is_some() &&
           (var.is_null() || (*var).env == (*lil).rootenv) {
        let mut proc_0: lil_getvar_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_getvar_callback_proc_t>((*lil).callback[7
                                                                                    as
                                                                                    std::os::raw::c_int
                                                                                    as
                                                                                    usize]);
        let mut newretval: lil_value_t = retval;
        if proc_0.expect("non-null function pointer")(lil, name,
                                                      &mut newretval) != 0 {
            retval = newretval
        }
    }
    return retval;
}