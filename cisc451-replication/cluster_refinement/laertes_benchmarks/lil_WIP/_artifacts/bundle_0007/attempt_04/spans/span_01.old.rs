pub unsafe extern "C" fn lil_to_string(mut val: lil_value_t)
 -> *const std::os::raw::c_char {
    return if !val.is_null() && (*val).l != 0 {
               (*val).d as *const std::os::raw::c_char
           } else { b"\x00" as *const u8 as *const std::os::raw::c_char };
}