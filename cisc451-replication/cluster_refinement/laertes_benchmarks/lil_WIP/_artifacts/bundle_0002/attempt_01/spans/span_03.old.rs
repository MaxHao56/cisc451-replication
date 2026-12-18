pub unsafe extern "C" fn lil_call(mut lil: lil_t,
                                  mut funcname: *const std::os::raw::c_char,
                                  mut argc: size_t,
                                  mut argv: *mut lil_value_t) -> lil_value_t {
    let mut cmd: lil_func_t = find_cmd(lil, funcname);
    let mut r: lil_value_t = 0 as lil_value_t;
    if !cmd.is_null() {
        if (*cmd).proc_0.is_some() {
            r =
                (*cmd).proc_0.expect("non-null function pointer")(lil, argc,
                                                                  argv)
        } else {
            let mut i: size_t = 0;
            lil_push_env(lil);
            (*(*lil).env).func = cmd;
            if (*(*cmd).argnames).c == 1 as std::os::raw::c_int as std::os::raw::c_ulong &&
                   strcmp(lil_to_string(*(*(*cmd).argnames).v.offset(0 as
                                                                         std::os::raw::c_int
                                                                         as
                                                                         isize)),
                          b"args\x00" as *const u8 as *const std::os::raw::c_char) ==
                       0 {
                let mut args: lil_list_t = lil_alloc_list();
                let mut argsval: lil_value_t = 0 as *mut _lil_value_t;
                i = 0 as std::os::raw::c_int as size_t;
                while i < argc {
                    lil_list_append(args,
                                    lil_clone_value(*argv.offset(i as
                                                                     isize)));
                    i = i.wrapping_add(1)
                }
                argsval = lil_list_to_value(args, 0 as std::os::raw::c_int);
                lil_set_var(lil,
                            b"args\x00" as *const u8 as *const std::os::raw::c_char,
                            argsval, 2 as std::os::raw::c_int);
                lil_free_value(argsval);
                lil_free_list(args);
            } else {
                i = 0 as std::os::raw::c_int as size_t;
                while i < (*(*cmd).argnames).c {
                    lil_set_var(lil,
                                lil_to_string(*(*(*cmd).argnames).v.offset(i
                                                                               as
                                                                               isize)),
                                if i < argc {
                                    *argv.offset(i as isize)
                                } else { 0 as lil_value_t },
                                2 as std::os::raw::c_int);
                    i = i.wrapping_add(1)
                }
            }
            r = lil_parse_value(lil, (*cmd).code, 1 as std::os::raw::c_int);
            lil_pop_env(lil);
        }
    }
    return r;
}