unsafe extern "C" fn get_dollarpart(mut lil: lil_t) -> lil_value_t {
    let mut val: lil_value_t = 0 as *mut _lil_value_t;
    let mut name: lil_value_t = 0 as *mut _lil_value_t;
    let mut tmp: lil_value_t = 0 as *mut _lil_value_t;
    (*lil).head = (*lil).head.wrapping_add(1);
    name = next_word(lil);
    tmp = alloc_value((*lil).dollarprefix);
    lil_append_val(tmp, name);
    lil_free_value(name);
    val = lil_parse_value(lil, tmp, 0 as std::os::raw::c_int);
    lil_free_value(tmp);
    return val;
}