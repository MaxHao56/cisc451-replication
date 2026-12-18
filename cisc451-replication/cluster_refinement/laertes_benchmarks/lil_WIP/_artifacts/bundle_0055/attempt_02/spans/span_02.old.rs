unsafe extern "C" fn lil_find_var(mut lil: lil_t, mut env: lil_env_t,
                                  mut name: *const std::os::raw::c_char)
 -> lil_var_t {
    let mut r: lil_var_t = lil_find_local_var(lil, env, name);
    return if !r.is_null() {
               r
           } else if env == (*lil).rootenv {
               0 as lil_var_t
           } else { lil_find_var(lil, (*lil).rootenv, name) };
}