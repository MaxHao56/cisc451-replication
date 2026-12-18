unsafe extern "C" fn ee_logor(mut ee: *mut expreval_t) {
    ee_logand(ee);
    ee_skip_spaces(ee);
    while (*ee).head < (*ee).len && (*ee).error == 0 &&
              (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                   '|' as i32 &&
                   *(*ee).code.offset((*ee).head.wrapping_add(1 as std::os::raw::c_int
                                                                  as
                                                                  std::os::raw::c_ulong)
                                          as isize) as std::os::raw::c_int ==
                       '|' as i32) {
        let mut odval: std::os::raw::c_double = (*ee).dval;
        let mut oival: lilint_t = (*ee).ival;
        (*ee).head =
            ((*ee).head as
                 std::os::raw::c_ulong).wrapping_add(2 as std::os::raw::c_int as
                                                 std::os::raw::c_ulong) as size_t as
                size_t;
        match (*ee).type_0 {
            1 => {
                ee_logand(ee);
                if (*ee).error != 0 { return }
                match (*ee).type_0 {
                    1 => {
                        (*ee).ival =
                            if odval != 0. || (*ee).dval != 0. {
                                1 as std::os::raw::c_int
                            } else { 0 as std::os::raw::c_int } as lilint_t;
                        (*ee).type_0 = 0 as std::os::raw::c_int
                    }
                    0 => {
                        (*ee).ival =
                            if odval != 0. || (*ee).ival != 0 {
                                1 as std::os::raw::c_int
                            } else { 0 as std::os::raw::c_int } as lilint_t
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            0 => {
                ee_logand(ee);
                if (*ee).error != 0 { return }
                match (*ee).type_0 {
                    1 => {
                        (*ee).ival =
                            if oival != 0 || (*ee).dval != 0. {
                                1 as std::os::raw::c_int
                            } else { 0 as std::os::raw::c_int } as lilint_t;
                        (*ee).type_0 = 0 as std::os::raw::c_int
                    }
                    0 => {
                        (*ee).ival =
                            if oival != 0 || (*ee).ival != 0 {
                                1 as std::os::raw::c_int
                            } else { 0 as std::os::raw::c_int } as lilint_t
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            _ => { (*ee).error = 2 as std::os::raw::c_int }
        }
        ee_skip_spaces(ee);
    };
}