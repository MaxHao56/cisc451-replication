pub unsafe extern "C" fn lil_set_var(mut lil: lil_t,
                                     mut name: *const std::os::raw::c_char,
                                     mut val: lil_value_t,
                                     mut local: std::os::raw::c_int) -> lil_var_t {
    let mut nvar: *mut lil_var_t = 0 as *mut lil_var_t;
    let mut env: lil_env_t =
        if local == 0 as std::os::raw::c_int { (*lil).rootenv } else { (*lil).env };
    let mut freeval: std::os::raw::c_int = 0 as std::os::raw::c_int;
    if *name.offset(0 as std::os::raw::c_int as isize) == 0 { return 0 as lil_var_t }
    if local != 2 as std::os::raw::c_int {
        let mut var: lil_var_t = lil_find_var(lil, env, name);
        if local == 3 as std::os::raw::c_int && !var.is_null() &&
               (*var).env == (*lil).rootenv && (*var).env != env {
            var = 0 as lil_var_t
        }
        if (var.is_null() && env == (*lil).rootenv ||
                !var.is_null() && (*var).env == (*lil).rootenv) &&
               (*lil).callback[6 as std::os::raw::c_int as usize].is_some() {
            let mut proc_0: lil_setvar_callback_proc_t =
                ::std::mem::transmute::<lil_callback_proc_t,
                                        lil_setvar_callback_proc_t>((*lil).callback[6
                                                                                        as
                                                                                        std::os::raw::c_int
                                                                                        as
                                                                                        usize]);
            let mut newval: lil_value_t = val;
            let mut r: std::os::raw::c_int =
                proc_0.expect("non-null function pointer")(lil, name,
                                                           &mut newval);
            if r < 0 as std::os::raw::c_int { return 0 as lil_var_t }
            if r != 0 { val = newval; freeval = 1 as std::os::raw::c_int }
        }
        if !var.is_null() {
            lil_free_value((*var).v);
            (*var).v = if freeval != 0 { val } else { lil_clone_value(val) };
            if !(*var).w.is_null() {
                let mut save_env: lil_env_t = 0 as *mut _lil_env_t;
                save_env = (*lil).env;
                (*lil).env = (*var).env;
                lil_free_value(lil_parse(lil, (*var).w,
                                         0 as std::os::raw::c_int as size_t,
                                         1 as std::os::raw::c_int));
                (*lil).env = save_env
            }
            return var
        }
    }
    nvar =
        realloc((*env).var as *mut std::os::raw::c_void,
                (::std::mem::size_of::<lil_var_t>() as
                     std::os::raw::c_ulong).wrapping_mul((*env).vars.wrapping_add(1 as
                                                                              std::os::raw::c_int
                                                                              as
                                                                              std::os::raw::c_ulong)))
            as *mut lil_var_t;
    if nvar.is_null() {
        /* TODO: report memory error */
        return 0 as lil_var_t
    }
    (*env).var = nvar;
    let ref mut fresh10 = *nvar.offset((*env).vars as isize);
    *fresh10 =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_var_t>() as std::os::raw::c_ulong) as
            lil_var_t;
    let ref mut fresh11 = (**nvar.offset((*env).vars as isize)).n;
    *fresh11 = strclone(name);
    let ref mut fresh12 = (**nvar.offset((*env).vars as isize)).w;
    *fresh12 = 0 as *mut std::os::raw::c_char;
    let ref mut fresh13 = (**nvar.offset((*env).vars as isize)).env;
    *fresh13 = env;
    let ref mut fresh14 = (**nvar.offset((*env).vars as isize)).v;
    *fresh14 = if freeval != 0 { val } else { lil_clone_value(val) };
    hm_put(&mut (*env).varmap, name,
           *nvar.offset((*env).vars as isize) as *mut std::os::raw::c_void);
    let fresh15 = (*env).vars;
    (*env).vars = (*env).vars.wrapping_add(1);
    return *nvar.offset(fresh15 as isize);
}