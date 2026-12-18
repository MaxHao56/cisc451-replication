unsafe extern "C" fn fnc_store(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut f: *mut FILE = 0 as *mut FILE;
    let mut buffer: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if (*lil).callback[3 as std::os::raw::c_int as usize].is_some() {
        let mut proc_0: lil_store_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_store_callback_proc_t>((*lil).callback[3
                                                                                   as
                                                                                   std::os::raw::c_int
                                                                                   as
                                                                                   usize]);
        proc_0.expect("non-null function pointer")(lil,
                                                   lil_to_string(*argv.offset(0
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  isize)),
                                                   lil_to_string(*argv.offset(1
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  isize)));
    } else {
        f =
            fopen(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
                  b"wb\x00" as *const u8 as *const std::os::raw::c_char);
        if f.is_null() { return 0 as lil_value_t }
        buffer = lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize));
        fwrite(buffer as *const std::os::raw::c_void,
               1 as std::os::raw::c_int as std::os::raw::c_ulong, strlen(buffer), f);
        fclose(f);
    }
    return lil_clone_value(*argv.offset(1 as std::os::raw::c_int as isize));
}