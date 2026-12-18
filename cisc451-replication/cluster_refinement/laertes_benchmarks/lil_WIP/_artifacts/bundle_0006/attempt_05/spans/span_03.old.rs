unsafe extern "C" fn fnc_jaileval(mut lil: lil_t, mut argc: size_t,
                                  mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0;
    let mut sublil: lil_t = 0 as *mut _lil_t;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut base: size_t = 0 as std::os::raw::c_int as size_t;
    if argc == 0 { return 0 as lil_value_t }
    if strcmp(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
              b"clean\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        base = 1 as std::os::raw::c_int as size_t;
        if argc == 1 as std::os::raw::c_int as std::os::raw::c_ulong {
            return 0 as lil_value_t
        }
    }
    sublil = lil_new();
    if base != 1 as std::os::raw::c_int as std::os::raw::c_ulong {
        i = (*lil).syscmds;
        while i < (*lil).cmds {
            let mut fnc: lil_func_t = *(*lil).cmd.offset(i as isize);
            if !(*fnc).proc_0.is_none() {
                lil_register(sublil, (*fnc).name, (*fnc).proc_0);
            }
            i = i.wrapping_add(1)
        }
    }
    r =
        lil_parse_value(sublil, *argv.offset(base as isize),
                        1 as std::os::raw::c_int);
    lil_free(sublil);
    return r;
}