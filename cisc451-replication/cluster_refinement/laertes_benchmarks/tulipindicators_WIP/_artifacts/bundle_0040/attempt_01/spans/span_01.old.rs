pub unsafe extern "C" fn print_array(mut p: *const std::os::raw::c_double,
                                     size: std::os::raw::c_int) {
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < size {
        if i != 0 { printf(b", \x00" as *const u8 as *const std::os::raw::c_char); }
        printf(b"%.1f\x00" as *const u8 as *const std::os::raw::c_char,
               *p.offset(i as isize));
        i += 1
    }
    printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
}