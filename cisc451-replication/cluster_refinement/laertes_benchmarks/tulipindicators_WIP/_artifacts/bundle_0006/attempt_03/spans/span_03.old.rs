unsafe fn main_0(mut argc: std::os::raw::c_int, mut argv: *mut *mut std::os::raw::c_char)
 -> std::os::raw::c_int {
    banner();
    if argc > 1 as std::os::raw::c_int {
        let mut info: *const ti_indicator_info =
            ti_find_indicator(*argv.offset(1 as std::os::raw::c_int as isize));
        if !info.is_null() { stress(info); }
    } else {
        let mut info_0: *const ti_indicator_info = ti_indicators.as_mut_ptr();
        loop  {
            stress(info_0);
            info_0 = info_0.offset(1);
            if (*info_0).name.is_null() { break ; }
        }
    }
    printf(b"\r                                                  \rDone\n\x00"
               as *const u8 as *const std::os::raw::c_char);
    return 0 as std::os::raw::c_int;
}