unsafe extern "C" fn fnc_write(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut i: size_t = 0;
    let mut msg: lil_value_t = lil_alloc_string(0 as *const std::os::raw::c_char);
    i = 0 as std::os::raw::c_int as size_t;
    while i < argc {
        if i != 0 { lil_append_char(msg, ' ' as i32 as std::os::raw::c_char); }
        lil_append_val(msg, *argv.offset(i as isize));
        i = i.wrapping_add(1)
    }
    lil_write(lil, lil_to_string(msg));
    lil_free_value(msg);
    return 0 as lil_value_t;
}