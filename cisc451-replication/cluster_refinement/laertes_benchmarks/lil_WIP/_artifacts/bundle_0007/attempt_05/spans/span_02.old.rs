unsafe extern "C" fn fnc_reflect(mut lil: lil_t, mut argc: size_t,
                                 mut argv: *mut lil_value_t) -> lil_value_t {
    let mut func: lil_func_t = 0 as *mut _lil_func_t;
    let mut type_0: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut i: size_t = 0;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc == 0 { return 0 as lil_value_t }
    type_0 = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    if strcmp(type_0, b"version\x00" as *const u8 as *const std::os::raw::c_char) == 0
       {
        return lil_alloc_string(b"0.1\x00" as *const u8 as
                                    *const std::os::raw::c_char)
    }
    if strcmp(type_0, b"args\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        func =
            find_cmd(lil,
                     lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize)));
        if func.is_null() || (*func).argnames.is_null() {
            return 0 as lil_value_t
        }
        return lil_list_to_value((*func).argnames, 1 as std::os::raw::c_int)
    }
    if strcmp(type_0, b"body\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        func =
            find_cmd(lil,
                     lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize)));
        if func.is_null() || (*func).proc_0.is_some() {
            return 0 as lil_value_t
        }
        return lil_clone_value((*func).code)
    }
    if strcmp(type_0, b"func-count\x00" as *const u8 as *const std::os::raw::c_char)
           == 0 {
        return lil_alloc_integer((*lil).cmds as lilint_t)
    }
    if strcmp(type_0, b"funcs\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        let mut funcs: lil_list_t = lil_alloc_list();
        i = 0 as std::os::raw::c_int as size_t;
        while i < (*lil).cmds {
            lil_list_append(funcs,
                            lil_alloc_string((**(*lil).cmd.offset(i as
                                                                      isize)).name));
            i = i.wrapping_add(1)
        }
        r = lil_list_to_value(funcs, 1 as std::os::raw::c_int);
        lil_free_list(funcs);
        return r
    }
    if strcmp(type_0, b"vars\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        let mut vars: lil_list_t = lil_alloc_list();
        let mut env: lil_env_t = (*lil).env;
        while !env.is_null() {
            i = 0 as std::os::raw::c_int as size_t;
            while i < (*env).vars {
                lil_list_append(vars,
                                lil_alloc_string((**(*env).var.offset(i as
                                                                          isize)).n));
                i = i.wrapping_add(1)
            }
            env = (*env).parent
        }
        r = lil_list_to_value(vars, 1 as std::os::raw::c_int);
        lil_free_list(vars);
        return r
    }
    if strcmp(type_0, b"globals\x00" as *const u8 as *const std::os::raw::c_char) == 0
       {
        let mut vars_0: lil_list_t = lil_alloc_list();
        i = 0 as std::os::raw::c_int as size_t;
        while i < (*(*lil).rootenv).vars {
            lil_list_append(vars_0,
                            lil_alloc_string((**(*(*lil).rootenv).var.offset(i
                                                                                 as
                                                                                 isize)).n));
            i = i.wrapping_add(1)
        }
        r = lil_list_to_value(vars_0, 1 as std::os::raw::c_int);
        lil_free_list(vars_0);
        return r
    }
    if strcmp(type_0, b"has-func\x00" as *const u8 as *const std::os::raw::c_char) ==
           0 {
        let mut target: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
        if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        target = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        return if hm_has(&mut (*lil).cmdmap, target) != 0 {
                   lil_alloc_string(b"1\x00" as *const u8 as
                                        *const std::os::raw::c_char)
               } else { 0 as lil_value_t }
    }
    if strcmp(type_0, b"has-var\x00" as *const u8 as *const std::os::raw::c_char) == 0
       {
        let mut target_0: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
        let mut env_0: lil_env_t = (*lil).env;
        if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        target_0 = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        while !env_0.is_null() {
            if hm_has(&mut (*env_0).varmap, target_0) != 0 {
                return lil_alloc_string(b"1\x00" as *const u8 as
                                            *const std::os::raw::c_char)
            }
            env_0 = (*env_0).parent
        }
        return 0 as lil_value_t
    }
    if strcmp(type_0, b"has-global\x00" as *const u8 as *const std::os::raw::c_char)
           == 0 {
        let mut target_1: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
        if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
        target_1 = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        i = 0 as std::os::raw::c_int as size_t;
        while i < (*(*lil).rootenv).vars {
            if strcmp(target_1,
                      (**(*(*lil).rootenv).var.offset(i as isize)).n) == 0 {
                return lil_alloc_string(b"1\x00" as *const u8 as
                                            *const std::os::raw::c_char)
            }
            i = i.wrapping_add(1)
        }
        return 0 as lil_value_t
    }
    if strcmp(type_0, b"error\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        return if !(*lil).err_msg.is_null() {
                   lil_alloc_string((*lil).err_msg)
               } else { 0 as lil_value_t }
    }
    if strcmp(type_0,
              b"dollar-prefix\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        let mut r_0: lil_value_t = 0 as *mut _lil_value_t;
        if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            return lil_alloc_string((*lil).dollarprefix)
        }
        r_0 = lil_alloc_string((*lil).dollarprefix);
        free((*lil).dollarprefix as *mut std::os::raw::c_void);
        (*lil).dollarprefix =
            strclone(lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize)));
        return r_0
    }
    if strcmp(type_0, b"this\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        let mut env_1: lil_env_t = (*lil).env;
        while env_1 != (*lil).rootenv && (*env_1).catcher_for.is_null() &&
                  (*env_1).func.is_null() {
            env_1 = (*env_1).parent
        }
        if !(*env_1).catcher_for.is_null() {
            return lil_alloc_string((*lil).catcher)
        }
        if env_1 == (*lil).rootenv {
            return lil_alloc_string((*lil).rootcode)
        }
        return if !(*env_1).func.is_null() {
                   (*(*env_1).func).code
               } else { 0 as lil_value_t }
    }
    if strcmp(type_0, b"name\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        let mut env_2: lil_env_t = (*lil).env;
        while env_2 != (*lil).rootenv && (*env_2).catcher_for.is_null() &&
                  (*env_2).func.is_null() {
            env_2 = (*env_2).parent
        }
        if !(*env_2).catcher_for.is_null() { return (*env_2).catcher_for }
        if env_2 == (*lil).rootenv { return 0 as lil_value_t }
        return if !(*env_2).func.is_null() {
                   lil_alloc_string((*(*env_2).func).name)
               } else { 0 as lil_value_t }
    }
    return 0 as lil_value_t;
}