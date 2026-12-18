pub unsafe extern "C" fn lil_alloc_string_len(mut str: *const std::os::raw::c_char,
                                              mut len: size_t)
 -> lil_value_t {
    return alloc_value_len(str, len);
}