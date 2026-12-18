unsafe extern "C" fn ee_paren(mut ee: *mut expreval_t) {
    ee_skip_spaces(ee);
    if *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int == '(' as i32 {
        (*ee).head = (*ee).head.wrapping_add(1);
        ee_expr(ee);
        ee_skip_spaces(ee);
        if *(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int ==
               ')' as i32 {
            (*ee).head = (*ee).head.wrapping_add(1)
        } else { (*ee).error = 1 as std::os::raw::c_int }
    } else { ee_element(ee); };
}