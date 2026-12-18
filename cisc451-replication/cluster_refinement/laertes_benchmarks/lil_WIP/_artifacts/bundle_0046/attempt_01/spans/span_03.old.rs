unsafe extern "C" fn fnc_subst(mut lil: lil_t, mut argc: size_t,
                               mut argv: *mut lil_value_t) -> lil_value_t {
    if argc < 1 as std::os::raw::c_int as std::os::raw::c_ulong { return 0 as lil_value_t }
    return lil_subst_to_value(lil, *argv.offset(0 as std::os::raw::c_int as isize));
}