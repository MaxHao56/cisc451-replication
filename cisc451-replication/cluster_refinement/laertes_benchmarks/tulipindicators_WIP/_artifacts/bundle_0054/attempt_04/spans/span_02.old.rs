pub unsafe extern "C" fn ti_volatility_start(mut options:
                                                 *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as
               std::os::raw::c_int; /* Multiplier, number of trading days in year. */
}