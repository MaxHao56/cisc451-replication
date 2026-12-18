pub unsafe extern "C" fn lil_eval_expr(mut lil: lil_t, mut code: lil_value_t)
 -> lil_value_t {
    let mut ee: expreval_t =
        expreval_t{code: 0 as *const std::os::raw::c_char,
                   len: 0,
                   head: 0,
                   ival: 0,
                   dval: 0.,
                   type_0: 0,
                   error: 0,};
    code = lil_subst_to_value(lil, code);
    if (*lil).error != 0 { return 0 as lil_value_t }
    ee.code = lil_to_string(code);
    /* an empty expression equals to 0 so that it can be used as a false value
     * in conditionals */
    if *ee.code.offset(0 as std::os::raw::c_int as isize) == 0 {
        lil_free_value(code);
        return lil_alloc_integer(0 as std::os::raw::c_int as lilint_t)
    }
    ee.head = 0 as std::os::raw::c_int as size_t;
    ee.len = (*code).l;
    ee.ival = 0 as std::os::raw::c_int as lilint_t;
    ee.dval = 0 as std::os::raw::c_int as std::os::raw::c_double;
    ee.type_0 = 0 as std::os::raw::c_int;
    ee.error = 0 as std::os::raw::c_int;
    ee_expr(&mut ee);
    lil_free_value(code);
    if ee.error != 0 {
        match ee.error {
            3 => {
                lil_set_error(lil,
                              b"division by zero in expression\x00" as
                                  *const u8 as *const std::os::raw::c_char);
            }
            2 => {
                lil_set_error(lil,
                              b"mixing invalid types in expression\x00" as
                                  *const u8 as *const std::os::raw::c_char);
            }
            1 => {
                lil_set_error(lil,
                              b"expression syntax error\x00" as *const u8 as
                                  *const std::os::raw::c_char);
            }
            _ => { }
        }
        return 0 as lil_value_t
    }
    if ee.type_0 == 0 as std::os::raw::c_int {
        return lil_alloc_integer(ee.ival)
    } else { return lil_alloc_double(ee.dval) };
}