pub unsafe extern "C" fn lil_append_val(mut val: lil_value_t,
                                        mut v: lil_value_t) -> std::os::raw::c_int {
    let mut new: *mut std::os::raw::c_char = 0 as *mut std::os::raw::c_char;
    if v.is_null() || (*v).l == 0 { return 1 as std::os::raw::c_int }
    new =
        realloc((*val).d as *mut std::os::raw::c_void,
                (*val).l.wrapping_add((*v).l).wrapping_add(1 as std::os::raw::c_int as
                                                               std::os::raw::c_ulong))
            as *mut std::os::raw::c_char;
    if new.is_null() { return 0 as std::os::raw::c_int }
    memcpy(new.offset((*val).l as isize) as *mut std::os::raw::c_void,
           (*v).d as *const std::os::raw::c_void,
           (*v).l.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong));
    (*val).d = new;
    (*val).l =
        ((*val).l as std::os::raw::c_ulong).wrapping_add((*v).l) as size_t as size_t;
    return 1 as std::os::raw::c_int;
}