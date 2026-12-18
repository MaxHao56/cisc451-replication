unsafe extern "C" fn fnc_charat(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut index: size_t = 0;
    let mut chstr: [std::os::raw::c_char; 2] = [0; 2];
    let mut str: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    str = lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize));
    index = lil_to_integer(*argv.offset(1 as std::os::raw::c_int as isize)) as size_t;
    if index >= strlen(str) { return 0 as lil_value_t }
    chstr[0 as std::os::raw::c_int as usize] = *str.offset(index as isize);
    chstr[1 as std::os::raw::c_int as usize] = 0 as std::os::raw::c_int as std::os::raw::c_char;
    return lil_alloc_string(chstr.as_mut_ptr());
}