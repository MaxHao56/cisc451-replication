pub unsafe extern "C" fn lil_append_string(mut val: lil_value_t,
                                           mut s: *const std::os::raw::c_char)
 -> std::os::raw::c_int {
    return lil_append_string_len(val, s, strlen(s));
}