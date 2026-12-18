unsafe extern "C" fn lil_find_local_var(mut lil: lil_t, mut env: lil_env_t,
                                        mut name: *const std::os::raw::c_char)
 -> lil_var_t {
    return hm_get(&mut (*env).varmap, name) as lil_var_t;
}