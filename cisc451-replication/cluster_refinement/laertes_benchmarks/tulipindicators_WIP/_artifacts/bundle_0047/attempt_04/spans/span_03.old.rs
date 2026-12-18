pub unsafe extern "C" fn test(mut fname: *const std::os::raw::c_char,
                              mut count: std::os::raw::c_int) {
    /*Read in test values from external file.*/
    printf(b"%s:\n\x00" as *const u8 as *const std::os::raw::c_char, fname);
    let mut fp: *mut FILE =
        fopen(fname, b"r\x00" as *const u8 as *const std::os::raw::c_char);
    if fp.is_null() {
        ltests += 1;
        if 0 as std::os::raw::c_int == 0 {
            lfails += 1;
            printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
                   159 as std::os::raw::c_int);
        }
        return
    }
    let mut line: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    loop  {
        line = next_line(fp);
        if line.is_null() { break ; }
        /*Looking for function name.*/
        if (*line.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int) <
               'a' as i32 ||
               *line.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int >
                   'z' as i32 {
            ltests += 1;
            if 0 as std::os::raw::c_int == 0 {
                lfails += 1;
                printf(b"%s:%d error \n\x00" as *const u8 as
                           *const std::os::raw::c_char,
                       b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
                       169 as std::os::raw::c_int);
            }
        } else {
            /*Found function*/
            let mut name: *mut std::os::raw::c_char =
                strtok(line,
                       b" \n\r\x00" as *const u8 as *const std::os::raw::c_char);
            let ts: std::os::raw::c_int = ltests;
            let fs: std::os::raw::c_int = lfails;
            let start: clock_t = clock();
            printf(b"\t%-16s\x00" as *const u8 as *const std::os::raw::c_char, name);
            test_ind_name(fp, name, count);
            printf(b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                       *const std::os::raw::c_char, ltests - ts - (lfails - fs),
                   lfails - fs,
                   clock().wrapping_sub(start).wrapping_mul(1000 as
                                                                std::os::raw::c_int as
                                                                std::os::raw::c_ulong).wrapping_div(1000000
                                                                                                as
                                                                                                std::os::raw::c_int
                                                                                                as
                                                                                                std::os::raw::c_ulong)
                       as std::os::raw::c_int);
        }
    }
    fclose(fp);
}