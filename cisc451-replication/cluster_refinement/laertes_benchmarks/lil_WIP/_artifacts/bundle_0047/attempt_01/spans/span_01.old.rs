pub unsafe extern "C" fn lil_clone_value(mut src: lil_value_t)
 -> lil_value_t {
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    if src.is_null() { return 0 as lil_value_t }
    val =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_value_t>() as std::os::raw::c_ulong) as
            lil_value_t;
    if val.is_null() { return 0 as lil_value_t }
    (*val).l = (*src).l;
    if (*src).l != 0 {
        (*val).d =
            malloc((*val).l.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong))
                as *mut std::os::raw::c_char;
        if (*val).d.is_null() {
            free(val as *mut std::os::raw::c_void);
            return 0 as lil_value_t
        }
        memcpy((*val).d as *mut std::os::raw::c_void, (*src).d as *const std::os::raw::c_void,
               (*val).l.wrapping_add(1 as std::os::raw::c_int as std::os::raw::c_ulong));
    } else { (*val).d = 0 as *mut std::os::raw::c_char }
    return val;
}