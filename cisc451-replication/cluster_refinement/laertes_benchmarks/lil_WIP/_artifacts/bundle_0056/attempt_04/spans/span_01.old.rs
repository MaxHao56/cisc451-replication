pub unsafe extern "C" fn lil_append_string_len(mut val: lil_value_t,
                                               mut s: *const std::os::raw::c_char,
                                               mut len: size_t)
 -> std::os::raw::c_int {
    let mut new: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    if s.is_null() || *s.offset(0 as std::os::raw::c_int as isize) == 0 {
        return 1 as std::os::raw::c_int
    }
    new =
        realloc((*val).d as *mut std::os::raw::c_void,
                (*val).l.wrapping_add(len).wrapping_add(1 as std::os::raw::c_int as
                                                            std::os::raw::c_ulong)) as
            *mut std::os::raw::c_char;
    if new.is_null() { return 0 as std::os::raw::c_int }
    memcpy(new.offset((*val).l as isize) as *mut std::os::raw::c_void,
           s as *const std::os::raw::c_void,
           len.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong));
    (*val).d = new;
    (*val).l =
        ((*val).l as std::os::raw::c_ulong).wrapping_add(len) as size_t as size_t;
    return 1 as std::os::raw::c_int;
}