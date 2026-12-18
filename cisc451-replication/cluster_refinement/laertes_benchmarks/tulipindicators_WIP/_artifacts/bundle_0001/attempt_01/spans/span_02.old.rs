pub unsafe extern "C" fn compare_arrays(mut a: *mut std::os::raw::c_double,
                                        mut b: *mut std::os::raw::c_double,
                                        mut size_a: std::os::raw::c_int,
                                        mut size_b: std::os::raw::c_int) {
    let mut i: std::os::raw::c_int = 0;
    ltests += 1;
    if size_a != size_b {
        lfails += 1;
        printf(b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               36 as std::os::raw::c_int, size_a, size_b);
    }
    if size_a != size_b {
        printf(b"Size mismatch.\n\x00" as *const u8 as *const std::os::raw::c_char);
    }
    i = 0 as std::os::raw::c_int;
    while i < size_a {
        ltests += 1;
        if fabs(*a.offset(i as isize) - *b.offset(i as isize)) > 0.001f64 {
            lfails += 1;
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as
                       *const std::os::raw::c_char,
                   b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
                   42 as std::os::raw::c_int, *a.offset(i as isize),
                   *b.offset(i as isize));
        }
        i += 1
    };
}