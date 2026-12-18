unsafe extern "C" fn alloc_value(mut str: *const std::os::raw::c_char)
 -> lil_value_t {
    return alloc_value_len(str,
                           if !str.is_null() {
                               strlen(str)
                           } else { 0 as std::os::raw::c_int as std::os::raw::c_ulong });
}