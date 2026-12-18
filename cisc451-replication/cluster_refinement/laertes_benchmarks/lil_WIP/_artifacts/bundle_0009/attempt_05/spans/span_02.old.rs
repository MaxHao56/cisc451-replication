unsafe extern "C" fn fnc_source(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut f: *mut FILE = 0 as *mut FILE;
    let mut size: size_t = 0;
    let mut buffer: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if (*lil).callback[4 as std::os::raw::c_int as usize].is_some() {
        let mut proc_0: lil_source_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_source_callback_proc_t>((*lil).callback[4
                                                                                    as
                                                                                    std::os::raw::c_int
                                                                                    as
                                                                                    usize]);
        buffer =
            proc_0.expect("non-null function pointer")(lil,
                                                       lil_to_string(*argv.offset(0
                                                                                      as
                                                                                      std::os::raw::c_int
                                                                                      as
                                                                                      isize)))
    } else if (*lil).callback[2 as std::os::raw::c_int as usize].is_some() {
        let mut proc_1: lil_read_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_read_callback_proc_t>((*lil).callback[2
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  usize]);
        buffer =
            proc_1.expect("non-null function pointer")(lil,
                                                       lil_to_string(*argv.offset(0
                                                                                      as
                                                                                      std::os::raw::c_int
                                                                                      as
                                                                                      isize)))
    } else {
        f =
            fopen(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
                  b"rb\x00" as *const u8 as *const std::os::raw::c_char);
        if f.is_null() { return 0 as lil_value_t }
        fseek(f, 0 as std::os::raw::c_int as std::os::raw::c_long, 2 as std::os::raw::c_int);
        size = ftell(f) as size_t;
        fseek(f, 0 as std::os::raw::c_int as std::os::raw::c_long, 0 as std::os::raw::c_int);
        buffer =
            malloc(size.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong)) as
                *mut std::os::raw::c_char;
        fread(buffer as *mut std::os::raw::c_void, 1 as std::os::raw::c_int as std::os::raw::c_ulong,
              size, f);
        *buffer.offset(size as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
        fclose(f);
    }
    r = lil_parse(lil, buffer, 0 as std::os::raw::c_int as size_t, 0 as std::os::raw::c_int);
    free(buffer as *mut std::os::raw::c_void);
    return r;
}