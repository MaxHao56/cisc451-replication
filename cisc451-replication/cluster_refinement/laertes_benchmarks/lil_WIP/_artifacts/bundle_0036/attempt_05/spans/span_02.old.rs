pub unsafe extern "C" fn lil_alloc_env(mut parent: lil_env_t) -> lil_env_t {
    let mut env: lil_env_t = 0 as *mut _lil_env_t;
    env =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_env_t>() as std::os::raw::c_ulong) as
            lil_env_t;
    (*env).parent = parent;
    return env;
}