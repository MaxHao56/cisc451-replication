unsafe extern "C" fn fnc_error(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    lil_set_error(lil,
                  if argc > 0 as std::os::raw::c_int as std::os::raw::c_ulong {
                      lil_to_string(*argv.offset(0 as std::os::raw::c_int as isize))
                  } else { 0 as *const std::os::raw::c_char });
    return 0 as lil_value_t;
}