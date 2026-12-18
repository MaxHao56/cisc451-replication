unsafe extern "C" fn fnc_quote(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    r = alloc_value(0 as *const std::os::raw::c_char);
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        if i != 0 { lil_append_char(r, ' ' as i32 as std::os::raw::c_char); }
        lil_append_val(r, *argv.offset(i as isize));
        i = i.wrapping_add(1)
    }
    return r;
}