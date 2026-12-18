unsafe extern "C" fn ee_shift(mut ee: *mut expreval_t) {
    ee_addsub(ee);
    ee_skip_spaces(ee);
    while (*ee).head < (*ee).len && (*ee).error == 0 &&
              (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                   '<' as i32 &&
                   *(*ee).code.offset((*ee).head.wrapping_add(1 as std::os::raw::c_int
                                                                  as
                                                                  std::os::raw::c_ulong)
                                          as isize) as std::os::raw::c_int ==
                       '<' as i32 ||
                   *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                       '>' as i32 &&
                       *(*ee).code.offset((*ee).head.wrapping_add(1 as
                                                                      std::os::raw::c_int
                                                                      as
                                                                      std::os::raw::c_ulong)
                                              as isize) as std::os::raw::c_int ==
                           '>' as i32) {
        let mut odval: std::os::raw::c_double = (*ee).dval;
        let mut oival: lilint_t = (*ee).ival;
        (*ee).head = (*ee).head.wrapping_add(1);
        match *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int {
            60 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_addsub(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).ival =
                                    (odval as lilint_t) <<
                                        (*ee).dval as lilint_t;
                                (*ee).type_0 = 0 as std::os::raw::c_int
                            }
                            0 => {
                                (*ee).ival = (odval as lilint_t) << (*ee).ival
                            }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    0 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_addsub(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).ival = oival << (*ee).dval as lilint_t;
                                (*ee).type_0 = 0 as std::os::raw::c_int
                            }
                            0 => { (*ee).ival = oival << (*ee).ival }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            62 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_addsub(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).ival =
                                    odval as lilint_t >>
                                        (*ee).dval as lilint_t;
                                (*ee).type_0 = 0 as std::os::raw::c_int
                            }
                            0 => {
                                (*ee).ival = odval as lilint_t >> (*ee).ival
                            }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    0 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_addsub(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).ival = oival >> (*ee).dval as lilint_t;
                                (*ee).type_0 = 0 as std::os::raw::c_int
                            }
                            0 => { (*ee).ival = oival >> (*ee).ival }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            _ => { }
        }
        ee_skip_spaces(ee);
    };
}