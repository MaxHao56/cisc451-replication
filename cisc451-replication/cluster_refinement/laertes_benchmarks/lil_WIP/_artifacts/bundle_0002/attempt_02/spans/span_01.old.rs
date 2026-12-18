pub unsafe extern "C" fn lil_parse(mut lil: lil_t,
                                   mut code: *const std::os::raw::c_char,
                                   mut codelen: size_t,
                                   mut funclevel: std::os::raw::c_int)
 -> lil_value_t {
    let mut save_code: *const std::os::raw::c_char = (*lil).code;
    let mut save_clen: size_t = (*lil).clen;
    let mut save_head: size_t = (*lil).head;
    let mut val: lil_value_t = 0 as lil_value_t;
    let mut words: lil_list_t = 0 as lil_list_t;
    if save_code.is_null() { (*lil).rootcode = code }
    (*lil).code = code;
    (*lil).clen = if codelen != 0 { codelen } else { strlen(code) };
    (*lil).head = 0 as std::os::raw::c_int as size_t;
    skip_spaces(lil);
    (*lil).parse_depth = (*lil).parse_depth.wrapping_add(1);
    if (*lil).parse_depth == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        (*lil).error = 0 as std::os::raw::c_int
    }
    if funclevel != 0 { (*(*lil).env).breakrun = 0 as std::os::raw::c_int }
    while (*lil).head < (*lil).clen && (*lil).error == 0 {
        if !words.is_null() { lil_free_list(words); }
        if !val.is_null() { lil_free_value(val); }
        val = 0 as lil_value_t;
        words = substitute(lil);
        if words.is_null() || (*lil).error != 0 { break ; }
        if (*words).c != 0 {
            let mut cmd: lil_func_t =
                find_cmd(lil,
                         lil_to_string(*(*words).v.offset(0 as std::os::raw::c_int as
                                                              isize)));
            if cmd.is_null() {
                if (**(*words).v.offset(0 as std::os::raw::c_int as isize)).l != 0 {
                    if !(*lil).catcher.is_null() {
                        if (*lil).in_catcher < 16384 as std::os::raw::c_int {
                            let mut args: lil_value_t =
                                0 as *mut _lil_value_t;
                            (*lil).in_catcher += 1;
                            lil_push_env(lil);
                            (*(*lil).env).catcher_for =
                                *(*words).v.offset(0 as std::os::raw::c_int as isize);
                            args = lil_list_to_value(words, 1 as std::os::raw::c_int);
                            lil_set_var(lil,
                                        b"args\x00" as *const u8 as
                                            *const std::os::raw::c_char, args,
                                        2 as std::os::raw::c_int);
                            lil_free_value(args);
                            val =
                                lil_parse(lil, (*lil).catcher,
                                          0 as std::os::raw::c_int as size_t,
                                          1 as std::os::raw::c_int);
                            lil_pop_env(lil);
                            (*lil).in_catcher -= 1
                        } else {
                            let mut msg: *mut std::os::raw::c_char =
                                malloc((**(*words).v.offset(0 as std::os::raw::c_int
                                                                as
                                                                isize)).l.wrapping_add(64
                                                                                           as
                                                                                           std::os::raw::c_int
                                                                                           as
                                                                                           std::os::raw::c_ulong))
                                    as *mut std::os::raw::c_char;
                            sprintf(msg,
                                    b"catcher limit reached while trying to call unknown function %s\x00"
                                        as *const u8 as *const std::os::raw::c_char,
                                    (**(*words).v.offset(0 as std::os::raw::c_int as
                                                             isize)).d);
                            lil_set_error_at(lil, (*lil).head, msg);
                            free(msg as *mut std::os::raw::c_void);
                            break ;
                        }
                    } else {
                        let mut msg_0: *mut std::os::raw::c_char =
                            malloc((**(*words).v.offset(0 as std::os::raw::c_int as
                                                            isize)).l.wrapping_add(32
                                                                                       as
                                                                                       std::os::raw::c_int
                                                                                       as
                                                                                       std::os::raw::c_ulong))
                                as *mut std::os::raw::c_char;
                        sprintf(msg_0,
                                b"unknown function %s\x00" as *const u8 as
                                    *const std::os::raw::c_char,
                                (**(*words).v.offset(0 as std::os::raw::c_int as
                                                         isize)).d);
                        lil_set_error_at(lil, (*lil).head, msg_0);
                        free(msg_0 as *mut std::os::raw::c_void);
                        break ;
                    }
                }
            }
            if !cmd.is_null() {
                if (*cmd).proc_0.is_some() {
                    let mut shead: size_t = (*lil).head;
                    val =
                        (*cmd).proc_0.expect("non-null function pointer")(lil,
                                                                          (*words).c.wrapping_sub(1
                                                                                                      as
                                                                                                      std::os::raw::c_int
                                                                                                      as
                                                                                                      std::os::raw::c_ulong),
                                                                          (*words).v.offset(1
                                                                                                as
                                                                                                std::os::raw::c_int
                                                                                                as
                                                                                                isize));
                    if (*lil).error == 2 as std::os::raw::c_int {
                        (*lil).error = 1 as std::os::raw::c_int;
                        (*lil).err_head = shead
                    }
                } else {
                    lil_push_env(lil);
                    (*(*lil).env).func = cmd;
                    if (*(*cmd).argnames).c ==
                           1 as std::os::raw::c_int as std::os::raw::c_ulong &&
                           strcmp(lil_to_string(*(*(*cmd).argnames).v.offset(0
                                                                                 as
                                                                                 std::os::raw::c_int
                                                                                 as
                                                                                 isize)),
                                  b"args\x00" as *const u8 as
                                      *const std::os::raw::c_char) == 0 {
                        let mut args_0: lil_value_t =
                            lil_list_to_value(words, 1 as std::os::raw::c_int);
                        lil_set_var(lil,
                                    b"args\x00" as *const u8 as
                                        *const std::os::raw::c_char, args_0,
                                    2 as std::os::raw::c_int);
                        lil_free_value(args_0);
                    } else {
                        let mut i: size_t = 0;
                        i = 0 as std::os::raw::c_int as size_t;
                        while i < (*(*cmd).argnames).c {
                            lil_set_var(lil,
                                        lil_to_string(*(*(*cmd).argnames).v.offset(i
                                                                                       as
                                                                                       isize)),
                                        if i <
                                               (*words).c.wrapping_sub(1 as
                                                                           std::os::raw::c_int
                                                                           as
                                                                           std::os::raw::c_ulong)
                                           {
                                            *(*words).v.offset(i.wrapping_add(1
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  std::os::raw::c_ulong)
                                                                   as isize)
                                        } else { (*lil).empty },
                                        2 as std::os::raw::c_int);
                            i = i.wrapping_add(1)
                        }
                    }
                    val = lil_parse_value(lil, (*cmd).code, 1 as std::os::raw::c_int);
                    lil_pop_env(lil);
                }
            }
        }
        if (*(*lil).env).breakrun != 0 { break ; }
        skip_spaces(lil);
        while ateol(lil) != 0 { (*lil).head = (*lil).head.wrapping_add(1) }
        skip_spaces(lil);
    }
    if (*lil).error != 0 &&
           (*lil).callback[5 as std::os::raw::c_int as usize].is_some() &&
           (*lil).parse_depth == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        let mut proc_0: lil_error_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_error_callback_proc_t>((*lil).callback[5
                                                                                   as
                                                                                   std::os::raw::c_int
                                                                                   as
                                                                                   usize]);
        proc_0.expect("non-null function pointer")(lil, (*lil).err_head,
                                                   (*lil).err_msg);
    }
    if !words.is_null() { lil_free_list(words); }
    (*lil).code = save_code;
    (*lil).clen = save_clen;
    (*lil).head = save_head;
    if funclevel != 0 && (*(*lil).env).retval_set != 0 {
        if !val.is_null() { lil_free_value(val); }
        val = (*(*lil).env).retval;
        (*(*lil).env).retval = 0 as lil_value_t;
        (*(*lil).env).retval_set = 0 as std::os::raw::c_int;
        (*(*lil).env).breakrun = 0 as std::os::raw::c_int
    }
    (*lil).parse_depth = (*lil).parse_depth.wrapping_sub(1);
    return if !val.is_null() {
               val
           } else { alloc_value(0 as *const std::os::raw::c_char) };
}