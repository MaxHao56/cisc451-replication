unsafe extern "C" fn repl() -> std::os::raw::c_int {
    let mut buffer: [std::os::raw::c_char; 16384] = [0; 16384];
    let mut lil: lil_t = lil_new();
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
    lil_register(lil, b"readline\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_readline as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    printf(b"Little Interpreted Language Interactive Shell\n\x00" as *const u8
               as *const std::os::raw::c_char);
    lil_callback(lil, 0 as std::os::raw::c_int,
                 ::std::mem::transmute::<Option<unsafe extern "C" fn(_: lil_t,
                                                                     _:
                                                                         lil_value_t)
                                                    -> ()>,
                                         lil_callback_proc_t>(Some(do_exit as
                                                                       unsafe extern "C" fn(_:
                                                                                                lil_t,
                                                                                            _:
                                                                                                lil_value_t)
                                                                           ->
                                                                               ())));
    while running != 0 {
        let mut result: lil_value_t = 0 as *mut _lil_value_t;
        let mut strres: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
        let mut err_msg: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
        let mut pos: size_t = 0;
        buffer[0 as std::os::raw::c_int as usize] = 0 as std::os::raw::c_int as std::os::raw::c_char;
        printf(b"# \x00" as *const u8 as *const std::os::raw::c_char);
        if fgets(buffer.as_mut_ptr(), 16384 as std::os::raw::c_int,
                 __stdinp).is_null() {
            break ;
        }
        result =
            lil_parse(lil, buffer.as_mut_ptr(), 0 as std::os::raw::c_int as size_t,
                      0 as std::os::raw::c_int);
        strres = lil_to_string(result);
        if *strres.offset(0 as std::os::raw::c_int as isize) != 0 {
            printf(b"%s\n\x00" as *const u8 as *const std::os::raw::c_char, strres);
        }
        lil_free_value(result);
        if lil_error(lil, &mut err_msg, &mut pos) != 0 {
            printf(b"error at %i: %s\n\x00" as *const u8 as
                       *const std::os::raw::c_char, pos as std::os::raw::c_int, err_msg);
        }
    }
    lil_free(lil);
    return exit_code;
}