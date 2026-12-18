pub unsafe extern "C" fn ti_hma_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let period: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let periodsqrt: std::os::raw::c_int =
        sqrt(period as std::os::raw::c_double) as std::os::raw::c_int;
    return period + periodsqrt - 2 as std::os::raw::c_int;
}