unsafe extern "C" fn fnc_substr(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut str: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut start: size_t = 0;
    let mut end: size_t = 0;
    let mut i: size_t = 0;
    let mut slen: size_t = 0;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    str = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    if *str.offset(0 as std::os::raw::c_int as isize) == 0 { return 0 as lil_value_t }
    slen = strlen(str);
    start =
        atoll(lil_to_string(*argv.offset(1 as std::os::raw::c_int as isize))) as
            size_t;
    end =
        if argc > 2 as std::os::raw::c_int as std::os::raw::c_ulong {
            atoll(lil_to_string(*argv.offset(2 as std::os::raw::c_int as isize))) as
                size_t
        } else { slen };
    if end > slen { end = slen }
    if start >= end { return 0 as lil_value_t }
    r = lil_alloc_string(b"\x00" as *const u8 as *const std::os::raw::c_char);
    i = start;
    while i < end {
        lil_append_char(r, *str.offset(i as isize));
        i = i.wrapping_add(1)
    }
    return r;
}