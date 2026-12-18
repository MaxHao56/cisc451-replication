unsafe extern "C" fn fnc_exit(mut lil: lil_t, mut argc: size_t,
                              mut argv: *mut lil_value_t) -> lil_value_t {
    if (*lil).callback[0 as std::os::raw::c_int as usize].is_some() {
        let mut proc_0: lil_exit_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_exit_callback_proc_t>((*lil).callback[0
                                                                                  as
                                                                                  std::os::raw::c_int
                                                                                  as
                                                                                  usize]);
        proc_0.expect("non-null function pointer")(lil,
                                                   if argc >
                                                          0 as std::os::raw::c_int as
                                                              std::os::raw::c_ulong {
                                                       *argv.offset(0 as
                                                                        std::os::raw::c_int
                                                                        as
                                                                        isize)
                                                   } else {
                                                       0 as lil_value_t
                                                   });
    }
    return 0 as lil_value_t;
}