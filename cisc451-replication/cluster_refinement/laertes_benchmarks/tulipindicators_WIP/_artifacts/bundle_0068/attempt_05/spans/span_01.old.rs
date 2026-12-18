pub unsafe extern "C" fn ti_cvi_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let n: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    return n * 2 as std::os::raw::c_int - 1 as std::os::raw::c_int;
}