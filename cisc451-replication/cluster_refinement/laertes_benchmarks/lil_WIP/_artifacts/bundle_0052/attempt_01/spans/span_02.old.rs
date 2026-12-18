unsafe extern "C" fn fnc_char(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    let mut s: [std::os::raw::c_char; 2] = [0; 2];
    if argc == 0 { return 0 as lil_value_t }
    s[0 as std::os::raw::c_int as usize] =
        lil_to_integer(*argv.offset(0 as std::os::raw::c_int as isize)) as
            std::os::raw::c_char;
    s[1 as std::os::raw::c_int as usize] = 0 as std::os::raw::c_int as std::os::raw::c_char;
    return lil_alloc_string(s.as_mut_ptr());
}