unsafe extern "C" fn fnc_ltrim(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    if argc == 0 { return 0 as lil_value_t }
    return real_trim(lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize)),
                     if argc < 2 as std::os::raw::c_int as std::os::raw::c_ulong {
                         b" \x0c\n\r\t\x0b\x00" as *const u8 as
                             *const std::os::raw::c_char
                     } else {
                         lil_to_string(*argv.offset(1 as std::os::raw::c_int as
                                                        isize))
                     }, 1 as std::os::raw::c_int, 0 as std::os::raw::c_int);
}