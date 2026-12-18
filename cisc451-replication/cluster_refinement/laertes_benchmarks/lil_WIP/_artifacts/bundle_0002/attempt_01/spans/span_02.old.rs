pub unsafe extern "C" fn lil_parse_value(mut lil: lil_t, mut val: lil_value_t,
                                         mut funclevel: std::os::raw::c_int)
 -> lil_value_t {
    if val.is_null() || (*val).d.is_null() || (*val).l == 0 {
        return alloc_value(0 as *const std::os::raw::c_char)
    }
    return lil_parse(lil, (*val).d, (*val).l, funclevel);
}