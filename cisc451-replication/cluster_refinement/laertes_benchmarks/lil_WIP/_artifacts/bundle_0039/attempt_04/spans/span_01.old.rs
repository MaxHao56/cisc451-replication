unsafe extern "C" fn fnc_writechar(mut lil: lil_t, mut argc: size_t,
                                   mut argv: *mut lil_value_t)
 -> lil_value_t {
    if argc == 0 { return 0 as lil_value_t }
    printf(b"%c\x00" as *const u8 as *const std::os::raw::c_char,
           lil_to_integer(*argv.offset(0 as std::os::raw::c_int as isize)) as
               std::os::raw::c_char as std::os::raw::c_int);
    return 0 as lil_value_t;
}