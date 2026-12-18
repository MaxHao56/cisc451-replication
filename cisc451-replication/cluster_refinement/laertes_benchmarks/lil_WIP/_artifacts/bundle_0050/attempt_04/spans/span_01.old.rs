pub unsafe extern "C" fn lil_alloc_string(mut str: *const std::os::raw::c_char)
 -> lil_value_t {
    return alloc_value(str);
}