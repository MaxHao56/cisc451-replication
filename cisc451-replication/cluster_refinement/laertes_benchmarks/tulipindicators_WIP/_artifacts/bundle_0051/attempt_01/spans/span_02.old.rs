pub unsafe extern "C" fn ti_macd_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    /* NB we return data before signal is strictly valid. */
    let long_period: std::os::raw::c_int =
        *options.offset(1 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    return long_period - 1 as std::os::raw::c_int;
}