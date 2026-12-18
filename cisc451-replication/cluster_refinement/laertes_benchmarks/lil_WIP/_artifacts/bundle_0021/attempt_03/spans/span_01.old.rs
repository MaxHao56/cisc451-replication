unsafe extern "C" fn nonint(mut argc: std::os::raw::c_int,
                            mut argv: *mut *const std::os::raw::c_char)
 -> std::os::raw::c_int {
    let mut lil: lil_t = lil_new();
    let mut filename: *const std::os::raw::c_char =
        *argv.offset(1 as std::os::raw::c_int as isize);
    let mut err_msg: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut pos: size_t = 0;
    let mut arglist: lil_list_t = lil_alloc_list();
    let mut args: lil_value_t = 0 as *mut _lil_value_t;
    let mut result: lil_value_t = 0 as *mut _lil_value_t;
    let mut tmpcode: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut i: std::os::raw::c_int = 0;
    lil_register(lil, b"writechar\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_writechar as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"system\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_system as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    i = 2 as std::os::raw::c_int;
    while i < argc {
        lil_list_append(arglist, lil_alloc_string(*argv.offset(i as isize)));
        i += 1
    }
    args = lil_list_to_value(arglist, 1 as std::os::raw::c_int);
    lil_free_list(arglist);
    lil_set_var(lil, b"argv\x00" as *const u8 as *const std::os::raw::c_char, args,
                0 as std::os::raw::c_int);
    lil_free_value(args);
    tmpcode =
        malloc(strlen(filename).wrapping_add(256 as std::os::raw::c_int as
                                                 std::os::raw::c_ulong)) as
            *mut std::os::raw::c_char;
    sprintf(tmpcode,
            b"set __lilmain:code__ [read {%s}]\nif [streq $__lilmain:code__ \'\'] {print There is no code in the file or the file does not exist} {eval $__lilmain:code__}\n\x00"
                as *const u8 as *const std::os::raw::c_char, filename);
    result =
        lil_parse(lil, tmpcode, 0 as std::os::raw::c_int as size_t, 1 as std::os::raw::c_int);
    free(tmpcode as *mut std::os::raw::c_void);
    lil_free_value(result);
    if lil_error(lil, &mut err_msg, &mut pos) != 0 {
        fprintf(__stderrp,
                b"lil: error at %i: %s\n\x00" as *const u8 as
                    *const std::os::raw::c_char, pos as std::os::raw::c_int, err_msg);
    }
    lil_free(lil);
    return exit_code;
}