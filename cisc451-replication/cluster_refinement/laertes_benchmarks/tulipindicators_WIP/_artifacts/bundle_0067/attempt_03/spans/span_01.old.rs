pub unsafe extern "C" fn ti_stoch_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let kperiod: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let kslow: std::os::raw::c_int =
        *options.offset(1 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let dperiod: std::os::raw::c_int =
        *options.offset(2 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    return kperiod + kslow + dperiod - 3 as std::os::raw::c_int;
}