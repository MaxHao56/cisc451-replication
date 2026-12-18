unsafe extern "C" fn fnc_if(mut lil: lil_t, mut argc: size_t,
                            mut argv: *mut lil_value_t) -> lil_value_t {
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut r: lil_value_t = 0 as lil_value_t;
    let mut base: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut not: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut v: std::os::raw::c_int = 0;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    if strcmp(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
              b"not\x00" as *const u8 as *const std::os::raw::c_char) == 0 {
        not = 1 as std::os::raw::c_int;
        base = not
    }
    if argc < (base as size_t).wrapping_add(2 as std::os::raw::c_int as std::os::raw::c_ulong)
       {
        return 0 as lil_value_t
    }
    val = lil_eval_expr(lil, *argv.offset(base as isize));
    if val.is_null() || (*lil).error != 0 { return 0 as lil_value_t }
    v = lil_to_boolean(val);
    if not != 0 { v = (v == 0) as std::os::raw::c_int }
    if v != 0 {
        r =
            lil_parse_value(lil,
                            *argv.offset((base + 1 as std::os::raw::c_int) as isize),
                            0 as std::os::raw::c_int)
    } else if argc >
                  (base as
                       size_t).wrapping_add(2 as std::os::raw::c_int as std::os::raw::c_ulong)
     {
        r =
            lil_parse_value(lil,
                            *argv.offset((base + 2 as std::os::raw::c_int) as isize),
                            0 as std::os::raw::c_int)
    }
    lil_free_value(val);
    return r;
}