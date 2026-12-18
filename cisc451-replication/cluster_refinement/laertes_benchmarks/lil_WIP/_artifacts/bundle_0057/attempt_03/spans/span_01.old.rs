pub unsafe extern "C" fn lil_get_var(mut lil: lil_t,
                                     mut name: *const std::os::raw::c_char)
 -> lil_value_t {
    return lil_get_var_or(lil, name, (*lil).empty);
}