unsafe extern "C" fn fnc_print(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    fnc_write(lil, argc, argv);
    lil_write(lil, b"\n\x00" as *const u8 as *const std::os::raw::c_char);
    return 0 as lil_value_t;
}