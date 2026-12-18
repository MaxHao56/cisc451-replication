pub unsafe extern "C" fn lil_write(mut lil: lil_t,
                                   mut msg: *const std::os::raw::c_char) {
    if (*lil).callback[1 as std::os::raw::c_int as usize].is_some() {
        let mut proc_0: lil_write_callback_proc_t =
            ::std::mem::transmute::<lil_callback_proc_t,
                                    lil_write_callback_proc_t>((*lil).callback[1
                                                                                   as
                                                                                   std::os::raw::c_int
                                                                                   as
                                                                                   usize]);
        proc_0.expect("non-null function pointer")(lil, msg);
    } else { printf(b"%s\x00" as *const u8 as *const std::os::raw::c_char, msg); };
}