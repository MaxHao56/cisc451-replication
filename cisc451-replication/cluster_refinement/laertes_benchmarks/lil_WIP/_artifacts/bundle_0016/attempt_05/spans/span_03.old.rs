unsafe extern "C" fn ee_unary(mut ee: *mut expreval_t) {
    ee_skip_spaces(ee);
    if (*ee).head < (*ee).len && (*ee).error == 0 &&
           (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                '-' as i32 ||
                *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                    '+' as i32 ||
                *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                    '~' as i32 ||
                *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
                    '!' as i32) {
        let fresh19 = (*ee).head;
        (*ee).head = (*ee).head.wrapping_add(1);
        let mut op: std::os::raw::c_char = *(*ee).code.offset(fresh19 as isize);
        ee_unary(ee);
        if (*ee).error != 0 { return }
        match op as std::os::raw::c_int {
            45 => {
                match (*ee).type_0 {
                    1 => { (*ee).dval = -(*ee).dval }
                    0 => { (*ee).ival = -(*ee).ival }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            126 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).ival = !((*ee).dval as lilint_t);
                        (*ee).type_0 = 0 as std::os::raw::c_int
                    }
                    0 => { (*ee).ival = !(*ee).ival }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            33 => {
                match (*ee).type_0 {
                    1 => {
                        (*ee).dval =
                            ((*ee).dval == 0.) as std::os::raw::c_int as
                                std::os::raw::c_double
                    }
                    0 => {
                        (*ee).ival =
                            ((*ee).ival == 0) as std::os::raw::c_int as lilint_t
                    }
                    _ => { (*ee).error = 2 as std::os::raw::c_int }
                }
            }
            43 | _ => { }
        }
    } else { ee_paren(ee); };
}