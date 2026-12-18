pub unsafe extern "C" fn ti_stochrsi_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int *
               2 as std::os::raw::c_int -
               1 as std::os::raw::c_int; /* If period = 0 then min-max = 0. */
}