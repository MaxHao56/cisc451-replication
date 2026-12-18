pub unsafe extern "C" fn lil_to_double(mut val: lil_value_t)
 -> std::os::raw::c_double {
    return atof(lil_to_string(val));
}