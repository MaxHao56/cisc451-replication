unsafe extern "C" fn fnc_unusedname(mut lil: lil_t, mut argc: size_t,
                                    mut argv: *mut lil_value_t)
 -> lil_value_t {
    return lil_unused_name(lil,
                           if argc > 0 as std::os::raw::c_int as std::os::raw::c_ulong {
                               lil_to_string(*argv.offset(0 as std::os::raw::c_int as
                                                              isize))
                           } else {
                               b"unusedname\x00" as *const u8 as
                                   *const std::os::raw::c_char
                           });
}