unsafe extern "C" fn real_inc(mut lil: lil_t,
                              mut varname: *const std::os::raw::c_char,
                              mut v: std::os::raw::c_float) -> lil_value_t {
    let mut pv: lil_value_t = lil_get_var(lil, varname);
    let mut dv: std::os::raw::c_double = lil_to_double(pv) + v as std::os::raw::c_double;
    if fmod(dv, 1 as std::os::raw::c_int as std::os::raw::c_double) != 0. {
        pv = lil_alloc_double(dv)
    } else { pv = lil_alloc_integer(dv as lilint_t) }
    lil_set_var(lil, varname, pv, 1 as std::os::raw::c_int);
    return pv;
}