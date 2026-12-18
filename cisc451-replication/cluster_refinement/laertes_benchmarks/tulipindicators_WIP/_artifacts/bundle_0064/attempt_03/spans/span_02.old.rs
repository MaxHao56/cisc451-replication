pub unsafe extern "C" fn ti_ultosc_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(2 as std::os::raw::c_int as isize) as std::os::raw::c_int;
}