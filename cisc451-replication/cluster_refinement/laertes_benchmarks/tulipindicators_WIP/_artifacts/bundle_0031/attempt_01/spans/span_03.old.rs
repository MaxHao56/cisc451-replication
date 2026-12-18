unsafe fn main_0() -> std::os::raw::c_int {
    printf(b"TI TEST SUITE\n\x00" as *const u8 as *const std::os::raw::c_char);
    let ts: std::os::raw::c_int = ltests;
    let fs: std::os::raw::c_int = lfails;
    let start: clock_t = clock();
    printf(b"\t%-16s\x00" as *const u8 as *const std::os::raw::c_char,
           b"buffer\x00" as *const u8 as *const std::os::raw::c_char);
    test_buffer();
    printf(b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
               *const std::os::raw::c_char, ltests - ts - (lfails - fs), lfails - fs,
           clock().wrapping_sub(start).wrapping_mul(1000 as std::os::raw::c_int as
                                                        std::os::raw::c_ulong).wrapping_div(1000000
                                                                                        as
                                                                                        std::os::raw::c_int
                                                                                        as
                                                                                        std::os::raw::c_ulong)
               as std::os::raw::c_int);
    let ts_0: std::os::raw::c_int = ltests;
    let fs_0: std::os::raw::c_int = lfails;
    let start_0: clock_t = clock();
    printf(b"\t%-16s\x00" as *const u8 as *const std::os::raw::c_char,
           b"version\x00" as *const u8 as *const std::os::raw::c_char);
    test_version();
    printf(b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
               *const std::os::raw::c_char, ltests - ts_0 - (lfails - fs_0),
           lfails - fs_0,
           clock().wrapping_sub(start_0).wrapping_mul(1000 as std::os::raw::c_int as
                                                          std::os::raw::c_ulong).wrapping_div(1000000
                                                                                          as
                                                                                          std::os::raw::c_int
                                                                                          as
                                                                                          std::os::raw::c_ulong)
               as std::os::raw::c_int);
    test(b"tests/untest.txt\x00" as *const u8 as *const std::os::raw::c_char,
         0 as std::os::raw::c_int);
    test(b"tests/atoz.txt\x00" as *const u8 as *const std::os::raw::c_char,
         1 as std::os::raw::c_int);
    test(b"tests/extra.txt\x00" as *const u8 as *const std::os::raw::c_char,
         1 as std::os::raw::c_int);
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < 104 as std::os::raw::c_int {
        if tested[i as usize] == 0 {
            printf(b"WARNING: no test for %s\n\x00" as *const u8 as
                       *const std::os::raw::c_char,
                   (*ti_indicators.as_mut_ptr().offset(i as isize)).name);
        }
        i += 1
    }
    if lfails == 0 as std::os::raw::c_int {
        printf(b"ALL TESTS PASSED (%d/%d)\n\x00" as *const u8 as
                   *const std::os::raw::c_char, ltests, ltests);
    } else {
        printf(b"%d TESTS FAILED (of %d)\n\x00" as *const u8 as
                   *const std::os::raw::c_char, lfails, ltests);
    }
    return (lfails != 0 as std::os::raw::c_int) as std::os::raw::c_int;
}