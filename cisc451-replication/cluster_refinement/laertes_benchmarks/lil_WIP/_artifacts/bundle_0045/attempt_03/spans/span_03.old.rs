unsafe extern "C" fn fnc_count(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    let mut list: lil_list_t = 0 as *mut _lil_list_t;
    let mut buff: [std::os::raw::c_char; 64] = [0; 64];
    if argc == 0 {
        return alloc_value(b"0\x00" as *const u8 as *const std::os::raw::c_char)
    }
    list = lil_subst_to_list(lil, *argv.offset(0 as std::os::raw::c_int as isize));
    sprintf(buff.as_mut_ptr(), b"%u\x00" as *const u8 as *const std::os::raw::c_char,
            (*list).c as std::os::raw::c_uint);
    lil_free_list(list);
    return alloc_value(buff.as_mut_ptr());
}