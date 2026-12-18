pub unsafe extern "C" fn lil_subst_to_list(mut lil: lil_t,
                                           mut code: lil_value_t)
 -> lil_list_t {
    let mut save_code: *const std::os::raw::c_char = (*lil).code;
    let mut save_clen: size_t = (*lil).clen;
    let mut save_head: size_t = (*lil).head;
    let mut save_igeol: std::os::raw::c_int = (*lil).ignoreeol;
    let mut words: lil_list_t = 0 as *mut _lil_list_t;
    (*lil).code = lil_to_string(code);
    (*lil).clen = (*code).l;
    (*lil).head = 0 as std::os::raw::c_int as size_t;
    (*lil).ignoreeol = 1 as std::os::raw::c_int;
    words = substitute(lil);
    if words.is_null() { words = lil_alloc_list() }
    (*lil).code = save_code;
    (*lil).clen = save_clen;
    (*lil).head = save_head;
    (*lil).ignoreeol = save_igeol;
    return words;
}