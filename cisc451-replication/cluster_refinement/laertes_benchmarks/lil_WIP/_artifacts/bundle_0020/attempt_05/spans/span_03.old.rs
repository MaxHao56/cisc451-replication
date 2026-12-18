unsafe extern "C" fn ee_expr(mut ee: *mut expreval_t) {
    ee_logor(ee);
    /* invalid expression doesn't really matter, it is only used to stop
     * the expression parsing. */
    if (*ee).error == 4 as std::os::raw::c_int {
        (*ee).error = 0 as std::os::raw::c_int;
        (*ee).ival = 1 as std::os::raw::c_int as lilint_t
    };
}