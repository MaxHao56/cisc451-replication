pub unsafe extern "C" fn lil_append_char(mut val: lil_value_t,
                                         mut ch: std::os::raw::c_char)
 -> std::os::raw::c_int {
    let mut new: *mut std::os::raw::c_char =
        realloc((*val).d as *mut std::os::raw::c_void,
                (*val).l.wrapping_add(2 as std::os::raw::c_int as std::os::raw::c_ulong)) as
            *mut std::os::raw::c_char;
    if new.is_null() { return 0 as std::os::raw::c_int }
    let fresh4 = (*val).l;
    (*val).l = (*val).l.wrapping_add(1);
    *new.offset(fresh4 as isize) = ch;
    *new.offset((*val).l as isize) = 0 as std::os::raw::c_int as std::os::raw::c_char;
    (*val).d = new;
    return 1 as std::os::raw::c_int;
}