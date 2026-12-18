unsafe extern "C" fn alloc_value_len(mut str: *const std::os::raw::c_char,
                                     mut len: size_t) -> lil_value_t {
    let mut val: lil_value_t =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_value_t>() as std::os::raw::c_ulong) as
            lil_value_t;
    if val.is_null() { return 0 as lil_value_t }
    if !str.is_null() {
        (*val).l = len;
        (*val).d =
            malloc(len.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong)) as
                *mut std::os::raw::c_char;
        if (*val).d.is_null() {
            free(val as *mut std::os::raw::c_void);
            return 0 as lil_value_t
        }
        memcpy((*val).d as *mut std::os::raw::c_void, str as *const std::os::raw::c_void,
               len);
        *(*val).d.offset(len as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char
    } else {
        (*val).l = 0 as std::os::raw::c_int as size_t;
        (*val).d = 0 as *mut std::os::raw::c_char
    }
    return val;
}