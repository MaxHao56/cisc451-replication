unsafe extern "C" fn get_bracketpart(mut lil: lil_t) -> lil_value_t {
    let mut cnt: size_t = 1 as std::os::raw::c_int as size_t;
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut cmd: lil_value_t = alloc_value(0 as *const std::os::raw::c_char);
    (*lil).head = (*lil).head.wrapping_add(1);
    while (*lil).head < (*lil).clen {
        if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
               '[' as i32 {
            (*lil).head = (*lil).head.wrapping_add(1);
            cnt = cnt.wrapping_add(1);
            lil_append_char(cmd, '[' as i32 as std::os::raw::c_char);
        } else if *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                      ']' as i32 {
            (*lil).head = (*lil).head.wrapping_add(1);
            cnt = cnt.wrapping_sub(1);
            if cnt == 0 as std::os::raw::c_int as std::os::raw::c_ulong { break ; }
            lil_append_char(cmd, ']' as i32 as std::os::raw::c_char);
        } else {
            let fresh16 = (*lil).head;
            (*lil).head = (*lil).head.wrapping_add(1);
            lil_append_char(cmd, *(*lil).code.offset(fresh16 as isize));
        }
    }
    val = lil_parse_value(lil, cmd, 0 as std::os::raw::c_int);
    lil_free_value(cmd);
    return val;
}