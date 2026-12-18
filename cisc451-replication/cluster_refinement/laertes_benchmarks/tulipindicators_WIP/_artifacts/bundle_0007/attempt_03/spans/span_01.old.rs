pub unsafe extern "C" fn ti_find_indicator(mut name: *const std::os::raw::c_char)
 -> *const ti_indicator_info {
    let mut imin: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut imax: std::os::raw::c_int =
        (::std::mem::size_of::<[ti_indicator_info; 105]>() as
             std::os::raw::c_ulong).wrapping_div(::std::mem::size_of::<ti_indicator_info>()
                                             as
                                             std::os::raw::c_ulong).wrapping_sub(2 as
                                                                             std::os::raw::c_int
                                                                             as
                                                                             std::os::raw::c_ulong)
            as std::os::raw::c_int;
    /*Binary search.*/
    while imax >= imin {
        let i: std::os::raw::c_int = imin + (imax - imin) / 2 as std::os::raw::c_int;
        let c: std::os::raw::c_int = strcmp(name, ti_indicators[i as usize].name);
        if c == 0 as std::os::raw::c_int {
            return ti_indicators.as_mut_ptr().offset(i as isize)
        } else {
            if c > 0 as std::os::raw::c_int {
                imin = i + 1 as std::os::raw::c_int
            } else { imax = i - 1 as std::os::raw::c_int }
        }
    }
    return 0 as *const ti_indicator_info;
}