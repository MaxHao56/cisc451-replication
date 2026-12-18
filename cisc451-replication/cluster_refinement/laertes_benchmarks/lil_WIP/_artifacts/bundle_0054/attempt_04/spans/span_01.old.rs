unsafe extern "C" fn do_exit(mut lil: lil_t, mut val: lil_value_t) {
    running = 0 as std::os::raw::c_int;
    exit_code = lil_to_integer(val) as std::os::raw::c_int;
}