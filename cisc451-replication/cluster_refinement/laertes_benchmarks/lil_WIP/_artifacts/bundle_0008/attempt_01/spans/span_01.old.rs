pub unsafe extern "C" fn lil_unused_name(mut lil: lil_t,
                                         mut part: *const std::os::raw::c_char)
 -> lil_value_t {
    let mut name: *mut std::os::raw::c_char =
        malloc(strlen(part).wrapping_add(64 as std::os::raw::c_int as std::os::raw::c_ulong))
            as *mut std::os::raw::c_char;
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut i: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < -(1 as std::os::raw::c_int) as size_t {
        sprintf(name,
                b"!!un!%s!%09u!nu!!\x00" as *const u8 as *const std::os::raw::c_char,
                part, i as std::os::raw::c_uint);
        if find_cmd(lil, name).is_null() {
            if lil_find_var(lil, (*lil).env, name).is_null() {
                val = lil_alloc_string(name);
                free(name as *mut std::os::raw::c_void);
                return val
            }
        }
        i = i.wrapping_add(1)
    }
    return 0 as lil_value_t;
}