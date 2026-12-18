pub unsafe extern "C" fn lil_callback(mut lil: lil_t, mut cb: std::os::raw::c_int,
                                      mut proc_0: lil_callback_proc_t) {
    if cb < 0 as std::os::raw::c_int || cb > 8 as std::os::raw::c_int { return }
    (*lil).callback[cb as usize] = proc_0;
}