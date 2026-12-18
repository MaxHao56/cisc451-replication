unsafe extern "C" fn find_cmd(mut lil: lil_t, mut name: *const std::os::raw::c_char)
 -> lil_func_t {
    return hm_get(&mut (*lil).cmdmap, name) as lil_func_t;
}