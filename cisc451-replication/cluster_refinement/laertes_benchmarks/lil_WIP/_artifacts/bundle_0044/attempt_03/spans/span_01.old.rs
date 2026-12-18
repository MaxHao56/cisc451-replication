pub unsafe extern "C" fn lil_subst_to_value(mut lil: lil_t,
                                            mut code: lil_value_t)
 -> lil_value_t {
    let mut words: lil_list_t = lil_subst_to_list(lil, code);
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    val = lil_list_to_value(words, 0 as std::os::raw::c_int);
    lil_free_list(words);
    return val;
}