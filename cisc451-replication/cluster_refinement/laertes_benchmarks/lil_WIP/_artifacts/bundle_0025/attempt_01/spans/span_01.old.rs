pub unsafe extern "C" fn lil_register(mut lil: lil_t,
                                      mut name: *const std::os::raw::c_char,
                                      mut proc_0: lil_func_proc_t)
 -> std::os::raw::c_int {
    let mut cmd: lil_func_t = add_func(lil, name);
    if cmd.is_null() { return 0 as std::os::raw::c_int }
    (*cmd).proc_0 = proc_0;
    return 1 as std::os::raw::c_int;
}