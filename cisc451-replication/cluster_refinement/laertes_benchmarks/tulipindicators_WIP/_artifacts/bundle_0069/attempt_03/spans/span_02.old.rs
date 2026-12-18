pub unsafe extern "C" fn ti_mass_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut sum_p: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
            1 as std::os::raw::c_int;
    /* The ema uses a hard-coded period of 9.
     * (9-1)*2 = 16 */
    return 16 as std::os::raw::c_int + sum_p;
}