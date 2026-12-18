pub unsafe extern "C" fn get_array(mut fp: *mut FILE,
                                   mut s: *mut std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut line: *mut std::os::raw::c_char = next_line(fp);
    if *line.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int != '{' as i32 {
        printf(b"Bad input\n\x00" as *const u8 as *const std::os::raw::c_char);
        ltests += 1;
        if 0 as std::os::raw::c_int == 0 {
            lfails += 1;
            printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
                   70 as std::os::raw::c_int);
        }
        return 0 as std::os::raw::c_int
    }
    //#pragma warning(disable:4996) //MSVC
    let mut num: *mut std::os::raw::c_char =
        strtok(line.offset(1 as std::os::raw::c_int as isize),
               b",}\r\n\x00" as *const u8 as *const std::os::raw::c_char);
    if num.is_null() { return 0 as std::os::raw::c_int }
    let mut inp: *mut std::os::raw::c_double = s;
    loop  {
        *inp = atof(num);
        inp = inp.offset(1);
        num =
            strtok(0 as *mut std::os::raw::c_char,
                   b",}\r\n\x00" as *const u8 as *const std::os::raw::c_char);
        if num.is_null() { break ; }
    }
    return inp.offset_from(s) as std::os::raw::c_long as std::os::raw::c_int;
}