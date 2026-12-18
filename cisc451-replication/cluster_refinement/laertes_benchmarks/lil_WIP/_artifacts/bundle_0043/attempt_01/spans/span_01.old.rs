pub unsafe extern "C" fn lil_list_to_value(mut list: lil_list_t,
                                           mut do_escape: std::os::raw::c_int)
 -> lil_value_t {
    let mut val: lil_value_t = alloc_value(0 as *const std::os::raw::c_char);
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as std::os::raw::c_int as size_t;
    while i < (*list).c {
        let mut escape: std::os::raw::c_int =
            if do_escape != 0 {
                needs_escape(lil_to_string(*(*list).v.offset(i as isize)))
            } else { 0 as std::os::raw::c_int };
        if i != 0 { lil_append_char(val, ' ' as i32 as std::os::raw::c_char); }
        if escape != 0 {
            lil_append_char(val, '{' as i32 as std::os::raw::c_char);
            j = 0 as std::os::raw::c_int as size_t;
            while j < (**(*list).v.offset(i as isize)).l {
                if *(**(*list).v.offset(i as isize)).d.offset(j as isize) as
                       std::os::raw::c_int == '{' as i32 {
                    lil_append_string(val,
                                      b"}\"\\o\"{\x00" as *const u8 as
                                          *const std::os::raw::c_char);
                } else if *(**(*list).v.offset(i as
                                                   isize)).d.offset(j as
                                                                        isize)
                              as std::os::raw::c_int == '}' as i32 {
                    lil_append_string(val,
                                      b"}\"\\c\"{\x00" as *const u8 as
                                          *const std::os::raw::c_char);
                } else {
                    lil_append_char(val,
                                    *(**(*list).v.offset(i as
                                                             isize)).d.offset(j
                                                                                  as
                                                                                  isize));
                }
                j = j.wrapping_add(1)
            }
            lil_append_char(val, '}' as i32 as std::os::raw::c_char);
        } else { lil_append_val(val, *(*list).v.offset(i as isize)); }
        i = i.wrapping_add(1)
    }
    return val;
}