pub unsafe extern "C" fn lil_new() -> lil_t {
    let mut lil: lil_t =
        calloc(1 as std::os::raw::c_int as std::os::raw::c_ulong,
               ::std::mem::size_of::<_lil_t>() as std::os::raw::c_ulong) as lil_t;
    (*lil).env = lil_alloc_env(0 as lil_env_t);
    (*lil).rootenv = (*lil).env;
    (*lil).empty = alloc_value(0 as *const std::os::raw::c_char);
    (*lil).dollarprefix =
        strclone(b"set \x00" as *const u8 as *const std::os::raw::c_char);
    hm_init(&mut (*lil).cmdmap);
    register_stdcmds(lil);
    return lil;
}