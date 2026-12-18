unsafe extern "C" fn ee_addsub(mut ee: *mut expreval_t) {
    ee_muldiv(ee);
    ee_skip_spaces(ee);
    while (*ee).head < (*ee).len && (*ee).error == 0 &&
              ee_invalidpunct(*(*ee).code.offset((*ee).head.wrapping_add(1 as
                                                                             std::os::raw::c_int
                                                                             as
                                                                             std::os::raw::c_ulong)
                                                     as isize) as std::os::raw::c_int)
                  == 0 &&
              (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                   '+' as i32 ||
                   *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                       '-' as i32) {
        let mut odval: std::os::raw::c_double = (*ee).dval;
        let mut oival: lilint_t = (*ee).ival;
        match *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int {
            43 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_muldiv(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => { (*ee).dval = (*ee).dval + odval }
                            0 => {
                                (*ee).dval =
                                    (*ee).ival as std::os::raw::c_double + odval;
                                (*ee).type_0 = 1 as std::os::raw::c_int
                            }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    0 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_muldiv(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).dval =
                                    (*ee).dval + oival as std::os::raw::c_double;
                                (*ee).type_0 = 1 as std::os::raw::c_int
                            }
                            0 => { (*ee).ival = (*ee).ival + oival }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            45 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_muldiv(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => { (*ee).dval = odval - (*ee).dval }
                            0 => {
                                (*ee).dval =
                                    odval - (*ee).ival as std::os::raw::c_double;
                                (*ee).type_0 = 1 as std::os::raw::c_int
                            }
                            _ => { (*ee).error = 2 as std::os::raw::c_int }
                        }
                    }
                    0 => {
                        (*ee).head = (*ee).head.wrapping_add(1);
                        ee_muldiv(ee);
                        if (*ee).error != 0 { return }
                        match (*ee).type_0 {
                            1 => {
                                (*ee).dval =
                                    oival as std::os::raw::c_double - (*ee).dval;
                                (*ee).type_0 = 1 as std::os::raw::c_int
                            }
                            0 => { (*ee).ival = oival - (*ee).ival }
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