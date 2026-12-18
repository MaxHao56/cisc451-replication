unsafe extern "C" fn ee_numeric_element(mut ee: *mut expreval_t) {
    let mut fpart: lilint_t = 0 as std::os::raw::c_int as lilint_t;
    let mut fpartlen: lilint_t = 1 as std::os::raw::c_int as lilint_t;
    (*ee).type_0 = 0 as std::os::raw::c_int;
    ee_skip_spaces(ee);
    (*ee).ival = 0 as std::os::raw::c_int as lilint_t;
    (*ee).dval = 0 as std::os::raw::c_int as std::os::raw::c_double;
    while (*ee).head < (*ee).len {
        if *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
               '.' as i32 {
            if (*ee).type_0 == 1 as std::os::raw::c_int { break ; }
            (*ee).type_0 = 1 as std::os::raw::c_int;
            (*ee).head = (*ee).head.wrapping_add(1)
        } else if isdigit(*(*ee).code.offset((*ee).head as isize) as
                              std::os::raw::c_int) == 0 {
            break ;
        }
        if (*ee).type_0 == 0 as std::os::raw::c_int {
            (*ee).ival =
                (*ee).ival * 10 as std::os::raw::c_int as std::os::raw::c_longlong +
                    (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int -
                         '0' as i32) as std::os::raw::c_longlong
        } else {
            fpart =
                fpart * 10 as std::os::raw::c_int as std::os::raw::c_longlong +
                    (*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int -
                         '0' as i32) as std::os::raw::c_longlong;
            fpartlen *= 10 as std::os::raw::c_int as std::os::raw::c_longlong
        }
        (*ee).head = (*ee).head.wrapping_add(1)
    }
    if (*ee).type_0 == 1 as std::os::raw::c_int {
        (*ee).dval =
            (*ee).ival as std::os::raw::c_double +
                fpart as std::os::raw::c_double / fpartlen as std::os::raw::c_double
    };
}