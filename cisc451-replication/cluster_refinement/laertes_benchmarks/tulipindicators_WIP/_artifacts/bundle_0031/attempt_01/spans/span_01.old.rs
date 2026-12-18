pub unsafe extern "C" fn test_version() {
    ltests += 1;
    if !(strcmp(b"0.8.4\x00" as *const u8 as *const std::os::raw::c_char,
                ti_version()) == 0 as std::os::raw::c_int) {
        lfails += 1;
        printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               183 as std::os::raw::c_int);
    }
    ltests += 1;
    if !(1537377628 as std::os::raw::c_int as std::os::raw::c_long == ti_build()) {
        lfails += 1;
        printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               184 as std::os::raw::c_int);
    };
}