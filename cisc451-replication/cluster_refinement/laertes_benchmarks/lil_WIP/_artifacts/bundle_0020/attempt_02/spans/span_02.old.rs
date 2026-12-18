unsafe extern "C" fn ee_element(mut ee: *mut expreval_t) {
    if isdigit(*(*ee).code.offset((*ee).head as isize) as std::os::raw::c_int) != 0 {
        ee_numeric_element(ee);
        return
    }
    /* for anything else that might creep in (usually from strings), we set the
     * value to 1 so that strings evaluate as "true" when used in conditional
     * expressions */
    (*ee).type_0 = 0 as std::os::raw::c_int;
    (*ee).ival = 1 as std::os::raw::c_int as lilint_t;
    (*ee).error = 4 as std::os::raw::c_int;
    /* special flag, will be cleared */
}